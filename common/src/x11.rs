//! The X11 window: shows the frame and reads keyboard and mouse.
//!
//! Frames are sent at 1x and only the rows that changed; the X server enlarges
//! them with RENDER. While playing, the pointer is grabbed and warped back to
//! the middle of the window, so the mouse can be moved without limit.

use std::error::Error;
use x11rb::connection::{Connection, RequestConnection};
use x11rb::properties::WmSizeHints;
use x11rb::protocol::render::{self, ConnectionExt as _, PictOp, Picture, Transform};
use x11rb::protocol::xproto::*;
use x11rb::protocol::Event;
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

pub const SHIFT: [u32; 2] = [0xffe1, 0xffe2];
pub const ENTER: [u32; 2] = [0xff0d, 0xff8d];
pub const ESCAPE: u32 = 0xff1b;
pub const UP: u32 = 0xff52;
pub const DOWN: u32 = 0xff54;
pub const LEFT: u32 = 0xff51;
pub const RIGHT: u32 = 0xff53;
pub const F2: u32 = 0xffbf;
pub const F3: u32 = 0xffc0;
pub const F7: u32 = 0xffc4;
pub const F11: u32 = 0xffc8;
pub const KEYPAD_1: u32 = 0xffb1;

/// What happened since the last frame.
#[derive(Default)]
pub struct Events {
    /// Keys pressed, as unshifted keysyms.
    pub keys: Vec<u32>,
    /// Left button pressed, in frame coordinates.
    pub click: Option<(i32, i32)>,
    /// Where the pointer is now while it is not grabbed, in frame coordinates.
    pub at: (i32, i32),
    /// Pointer position when it moved, in frame coordinates.
    pub pointer: Option<(i32, i32)>,
    pub held: bool,
    /// Right button pressed.
    pub right_click: bool,
    /// Mouse movement while grabbed.
    pub dx: i32,
    pub dy: i32,
    pub lost_focus: bool,
    pub quit: bool,
}

pub struct Screen {
    conn: RustConnection,
    root: Window,
    win: Window,
    gc: Gcontext,
    pixmap: Pixmap,
    frame: Picture,
    target: Picture,
    wm_delete: Atom,
    wm_state: Atom,
    state_fullscreen: Atom,
    blank_cursor: Cursor,
    /// The ring shown as the pointer, and the frame scale it was made for.
    ring: Option<(usize, Cursor)>,
    hidden: bool,
    depth: u8,
    bytes: usize,
    masks: [u32; 3],
    width: usize,
    height: usize,
    window: (u16, u16),
    previous: Vec<u32>,
    redraw: bool,
    resized: bool,
    fullscreen: bool,
    focused: bool,
    grabbed: bool,
    /// Wanted by the game; taken as soon as the server allows it.
    grab_wanted: bool,
    keysyms: Vec<u32>,
    min_keycode: u8,
    keymap: [u8; 32],
}

fn scale_for(window: (u16, u16), width: usize, height: usize) -> usize {
    (window.0 as usize / width)
        .min(window.1 as usize / height)
        .max(1)
}

impl Screen {
    pub fn open(
        title: &str,
        class: &str,
        icon: &[u32],
        width: usize,
        height: usize,
        fullscreen: bool,
    ) -> Result<Self, Box<dyn Error>> {
        let (conn, number) = x11rb::connect(None)?;
        let setup = conn.setup();
        let screen = &setup.roots[number];
        let (depth, root, visual_id) = (screen.root_depth, screen.root, screen.root_visual);
        let bpp = setup
            .pixmap_formats
            .iter()
            .find(|f| f.depth == depth)
            .map_or(0, |f| f.bits_per_pixel);
        let masks = screen
            .allowed_depths
            .iter()
            .flat_map(|d| &d.visuals)
            .find(|v| v.visual_id == visual_id && v.class == VisualClass::TRUE_COLOR)
            .map(|v| [v.red_mask, v.green_mask, v.blue_mask])
            .filter(|_| (bpp == 16 || bpp == 32) && setup.image_byte_order == ImageOrder::LSB_FIRST)
            .ok_or_else(|| format!("unsupported screen format: depth {depth}, {bpp} bpp"))?;
        if conn
            .extension_information(render::X11_EXTENSION_NAME)?
            .is_none()
        {
            return Err("the X server has no RENDER extension".into());
        }
        conn.render_query_version(0, 11)?.reply()?;
        let picture_format = conn
            .render_query_pict_formats()?
            .reply()?
            .screens
            .iter()
            .flat_map(|s| &s.depths)
            .flat_map(|d| &d.visuals)
            .find(|v| v.visual == visual_id)
            .map(|v| v.format)
            .ok_or("the X server cannot scale this screen format")?;

        // 2x when it fits together with a title bar and a task bar.
        let fits = screen.width_in_pixels as usize >= width * 2
            && screen.height_in_pixels as usize >= height * 2 + 60;
        let scale = if fits { 2 } else { 1 };
        let window = ((width * scale) as u16, (height * scale) as u16);

        let (win, gc, pixmap) = (
            conn.generate_id()?,
            conn.generate_id()?,
            conn.generate_id()?,
        );
        conn.create_window(
            depth,
            win,
            root,
            0,
            0,
            window.0,
            window.1,
            0,
            WindowClass::INPUT_OUTPUT,
            visual_id,
            &CreateWindowAux::new()
                .background_pixel(screen.black_pixel)
                .event_mask(
                    EventMask::EXPOSURE
                        | EventMask::KEY_PRESS
                        | EventMask::BUTTON_PRESS
                        | EventMask::POINTER_MOTION
                        | EventMask::FOCUS_CHANGE
                        | EventMask::STRUCTURE_NOTIFY,
                ),
        )?;
        conn.create_pixmap(depth, pixmap, win, width as u16, height as u16)?;
        conn.create_gc(gc, pixmap, &CreateGCAux::new().graphics_exposures(0))?;
        let (frame, target) = (conn.generate_id()?, conn.generate_id()?);
        conn.render_create_picture(frame, pixmap, picture_format, &Default::default())?;
        conn.render_create_picture(target, win, picture_format, &Default::default())?;
        conn.render_set_picture_filter(frame, b"nearest", &[])?;

        // An empty mask makes the mouse pointer invisible.
        let (blank, blank_cursor, blank_gc) = (
            conn.generate_id()?,
            conn.generate_id()?,
            conn.generate_id()?,
        );
        conn.create_pixmap(1, blank, win, 1, 1)?;
        conn.create_gc(blank_gc, blank, &CreateGCAux::new().foreground(0))?;
        conn.poly_fill_rectangle(
            blank,
            blank_gc,
            &[Rectangle {
                x: 0,
                y: 0,
                width: 1,
                height: 1,
            }],
        )?;
        conn.create_cursor(blank_cursor, blank, blank, 0, 0, 0, 0, 0, 0, 0, 0)?;

        let atom = |name: &[u8]| -> Result<Atom, Box<dyn Error>> {
            Ok(conn.intern_atom(false, name)?.reply()?.atom)
        };
        let (wm_protocols, wm_delete) = (atom(b"WM_PROTOCOLS")?, atom(b"WM_DELETE_WINDOW")?);
        let (wm_state, state_fullscreen) =
            (atom(b"_NET_WM_STATE")?, atom(b"_NET_WM_STATE_FULLSCREEN")?);
        let net_wm_icon = atom(b"_NET_WM_ICON")?;
        conn.change_property32(
            PropMode::REPLACE,
            win,
            wm_protocols,
            AtomEnum::ATOM,
            &[wm_delete],
        )?;
        conn.change_property8(
            PropMode::REPLACE,
            win,
            AtomEnum::WM_NAME,
            AtomEnum::STRING,
            title.as_bytes(),
        )?;
        conn.change_property8(
            PropMode::REPLACE,
            win,
            AtomEnum::WM_CLASS,
            AtomEnum::STRING,
            class.as_bytes(),
        )?;
        conn.change_property32(
            PropMode::REPLACE,
            win,
            net_wm_icon,
            AtomEnum::CARDINAL,
            icon,
        )?;
        let mut hints = WmSizeHints::new();
        hints.min_size = Some((width as i32, height as i32));
        hints.set_normal_hints(&conn, win)?;

        let min_keycode = setup.min_keycode;
        let map = conn
            .get_keyboard_mapping(min_keycode, setup.max_keycode - min_keycode + 1)?
            .reply()?;
        let per = (map.keysyms_per_keycode as usize).max(1);
        let keysyms = map.keysyms.chunks(per).map(|s| s[0]).collect();

        let mut this = Self {
            root,
            win,
            gc,
            pixmap,
            frame,
            target,
            wm_delete,
            wm_state,
            state_fullscreen,
            blank_cursor,
            ring: None,
            hidden: false,
            depth,
            masks,
            width,
            height,
            window,
            keysyms,
            min_keycode,
            bytes: bpp as usize / 8,
            previous: vec![0; width * height],
            redraw: true,
            resized: true,
            fullscreen: false,
            focused: false,
            grabbed: false,
            grab_wanted: false,
            keymap: [0; 32],
            conn,
        };
        this.conn.map_window(win)?;
        if fullscreen {
            this.toggle_fullscreen()?;
        }
        this.conn.flush()?;
        Ok(this)
    }

    pub fn toggle_fullscreen(&mut self) -> Result<(), Box<dyn Error>> {
        self.fullscreen = !self.fullscreen;
        let data = [self.fullscreen as u32, self.state_fullscreen, 0, 1, 0];
        let message = ClientMessageEvent::new(32, self.win, self.wm_state, data);
        self.conn.send_event(
            false,
            self.root,
            EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
            message,
        )?;
        Ok(())
    }

    /// Takes or releases the mouse.
    pub fn grab(&mut self, on: bool) -> Result<(), Box<dyn Error>> {
        self.grab_wanted = on;
        if !on && self.grabbed {
            self.conn.ungrab_pointer(x11rb::CURRENT_TIME)?;
            self.grabbed = false;
        }
        Ok(())
    }

    /// Shows the pointer as an aim circle, or as usual. The X server draws it,
    /// so it follows a mouse or pen tablet without waiting for the game.
    pub fn aim_cursor(&mut self, on: bool) -> Result<(), Box<dyn Error>> {
        let wanted = on.then(|| scale_for(self.window, self.width, self.height).min(3));
        if wanted == self.ring.map(|r| r.0) {
            return Ok(());
        }
        let cursor = match wanted {
            Some(scale) => self.make_ring(scale)?,
            None => x11rb::NONE,
        };
        self.conn
            .change_window_attributes(self.win, &ChangeWindowAttributesAux::new().cursor(cursor))?;
        if let Some((_, old)) = self.ring.take() {
            self.conn.free_cursor(old)?;
        }
        self.ring = wanted.map(|scale| (scale, cursor));
        Ok(())
    }

    /// Hides the pointer over the window, or shows it as usual, for games
    /// that do not aim with it.
    pub fn hide_cursor(&mut self, on: bool) -> Result<(), Box<dyn Error>> {
        if on != self.hidden {
            let cursor = if on { self.blank_cursor } else { x11rb::NONE };
            let change = ChangeWindowAttributesAux::new().cursor(cursor);
            self.conn.change_window_attributes(self.win, &change)?;
            self.hidden = on;
        }
        Ok(())
    }

    /// A white ring with a dot and four ticks, edged in black.
    fn make_ring(&self, scale: usize) -> Result<Cursor, Box<dyn Error>> {
        let radius = 9.0 * scale as f32;
        let middle = radius as i16 + 3;
        let size = middle as u16 * 2 + 1;
        let thick = scale as f32 * 0.6;
        let (mut white, mut edged) = (Vec::new(), Vec::new());
        for y in 0..size as i16 {
            for x in 0..size as i16 {
                let (i, j) = ((x - middle) as f32, (y - middle) as f32);
                let d = (i * i + j * j).sqrt();
                let along = i.abs().min(j.abs());
                let tick = d > radius - 4.0 && d <= radius + 2.0;
                // Distance outside the painted shape.
                let mut off = ((d - radius).abs() - thick).min(d - thick * 1.5);
                if tick {
                    off = off.min(along - thick);
                }
                if off <= 0.0 {
                    white.push(Point { x, y });
                }
                if off <= 1.2 {
                    edged.push(Point { x, y });
                }
            }
        }
        let cursor = self.conn.generate_id()?;
        let mut bitmaps = [0; 2];
        for (bitmap, points) in bitmaps.iter_mut().zip([&white, &edged]) {
            *bitmap = self.conn.generate_id()?;
            let gc = self.conn.generate_id()?;
            self.conn.create_pixmap(1, *bitmap, self.win, size, size)?;
            self.conn
                .create_gc(gc, *bitmap, &CreateGCAux::new().foreground(0))?;
            let all = Rectangle {
                x: 0,
                y: 0,
                width: size,
                height: size,
            };
            self.conn.poly_fill_rectangle(*bitmap, gc, &[all])?;
            self.conn.change_gc(gc, &ChangeGCAux::new().foreground(1))?;
            self.conn
                .poly_point(CoordMode::ORIGIN, *bitmap, gc, points)?;
            self.conn.free_gc(gc)?;
        }
        let hot = middle as u16;
        self.conn
            .create_cursor(
                cursor, bitmaps[0], bitmaps[1], 65535, 65535, 65535, 0, 0, 0, hot, hot,
            )?
            .check()?;
        for bitmap in bitmaps {
            self.conn.free_pixmap(bitmap)?;
        }
        Ok(cursor)
    }

    fn centre(&self) -> (i16, i16) {
        (self.window.0 as i16 / 2, self.window.1 as i16 / 2)
    }

    fn warp(&self) -> Result<(), Box<dyn Error>> {
        let (x, y) = self.centre();
        self.conn
            .warp_pointer(x11rb::NONE, self.win, 0, 0, 0, 0, x, y)?;
        Ok(())
    }

    fn try_grab(&mut self) -> Result<(), Box<dyn Error>> {
        let status = self
            .conn
            .grab_pointer(
                false,
                self.win,
                EventMask::BUTTON_PRESS | EventMask::BUTTON_RELEASE,
                GrabMode::ASYNC,
                GrabMode::ASYNC,
                self.win,
                self.blank_cursor,
                x11rb::CURRENT_TIME,
            )?
            .reply()?
            .status;
        if status == GrabStatus::SUCCESS {
            self.grabbed = true;
            self.warp()?;
        }
        Ok(())
    }

    /// Window position to frame position.
    fn to_frame(&self, x: i16, y: i16) -> (i32, i32) {
        let scale = scale_for(self.window, self.width, self.height) as i32;
        let left = (self.window.0 as i32 - self.width as i32 * scale) / 2;
        let top = (self.window.1 as i32 - self.height as i32 * scale) / 2;
        (
            (x as i32 - left).div_euclid(scale),
            (y as i32 - top).div_euclid(scale),
        )
    }

    /// True while one of the keysyms is held down.
    pub fn down(&self, wanted: &[u32]) -> bool {
        self.focused
            && self.keysyms.iter().enumerate().any(|(i, s)| {
                let code = i + self.min_keycode as usize;
                wanted.contains(s) && self.keymap[code / 8] & (1 << (code % 8)) != 0
            })
    }

    pub fn poll(&mut self) -> Result<Events, Box<dyn Error>> {
        let mut out = Events::default();
        // The round trip also keeps frames from queueing up in the X server.
        self.keymap = self.conn.query_keymap()?.reply()?.keys;
        if self.grab_wanted && !self.grabbed && self.focused {
            self.try_grab()?;
        } else {
            // Read and put back in one go, so no movement gets lost in between.
            let pointer = self.conn.query_pointer(self.win)?;
            let (cx, cy) = self.centre();
            if self.grabbed {
                self.warp()?;
            }
            let pointer = pointer.reply()?;
            out.held = self.focused && pointer.mask.contains(KeyButMask::BUTTON1);
            out.at = self.to_frame(pointer.win_x, pointer.win_y);
            if self.grabbed {
                out.dx = (pointer.win_x - cx) as i32;
                out.dy = (pointer.win_y - cy) as i32;
            }
        }
        while let Some(event) = self.conn.poll_for_event()? {
            match event {
                Event::Expose(_) => self.redraw = true,
                Event::ConfigureNotify(e) if (e.width, e.height) != self.window => {
                    self.window = (e.width, e.height);
                    self.resized = true;
                    if self.grabbed {
                        self.warp()?;
                        (out.dx, out.dy) = (0, 0);
                    }
                }
                Event::FocusIn(e) if e.mode != NotifyMode::GRAB && e.mode != NotifyMode::UNGRAB => {
                    self.focused = true
                }
                Event::FocusOut(e)
                    if e.mode != NotifyMode::GRAB && e.mode != NotifyMode::UNGRAB =>
                {
                    self.focused = false;
                    out.lost_focus = true;
                }
                Event::KeyPress(e) => {
                    self.focused = true;
                    if let Some(&s) = self.keysyms.get((e.detail - self.min_keycode) as usize) {
                        out.keys.push(s);
                    }
                }
                Event::ButtonPress(e) if e.detail == 1 => {
                    self.focused = true;
                    out.click = Some(self.to_frame(e.event_x, e.event_y));
                }
                Event::ButtonPress(e) if e.detail == 3 => {
                    self.focused = true;
                    out.right_click = true;
                }
                Event::MotionNotify(e) if !self.grabbed => {
                    out.pointer = Some(self.to_frame(e.event_x, e.event_y))
                }
                Event::ClientMessage(e) if e.data.as_data32()[0] == self.wm_delete => {
                    out.quit = true
                }
                _ => {}
            }
        }
        Ok(out)
    }

    fn convert(&self, c: u32) -> u32 {
        let channel = |v: u32, mask: u32| {
            let bits = mask.count_ones().min(8);
            ((v & 0xff) >> (8 - bits)) << (mask.trailing_zeros() & 31)
        };
        channel(c >> 16, self.masks[0]) | channel(c >> 8, self.masks[1]) | channel(c, self.masks[2])
    }

    pub fn present(&mut self, buffer: &[u32]) -> Result<(), Box<dyn Error>> {
        let (w, h) = (self.width, self.height);
        let scale = scale_for(self.window, w, h);
        if self.resized {
            let step = 65536 / scale as i32;
            self.conn.render_set_picture_transform(
                self.frame,
                Transform {
                    matrix11: step,
                    matrix12: 0,
                    matrix13: 0,
                    matrix21: 0,
                    matrix22: step,
                    matrix23: 0,
                    matrix31: 0,
                    matrix32: 0,
                    matrix33: 65536,
                },
            )?;
            self.conn.clear_area(false, self.win, 0, 0, 0, 0)?;
            self.redraw = true;
            self.resized = false;
        }
        let left = (self.window.0 as i32 - (w * scale) as i32) / 2;
        let top = (self.window.1 as i32 - (h * scale) as i32) / 2;
        let line = (w * self.bytes).next_multiple_of(4);
        let most = ((self.conn.maximum_request_bytes() - 64) / line).clamp(1, h);
        let mut y = 0;
        while y < h {
            let changed =
                |s: &Self, y: usize| s.redraw || buffer[y * w..][..w] != s.previous[y * w..][..w];
            if !changed(self, y) {
                y += 1;
                continue;
            }
            let start = y;
            while y < h && y - start < most && changed(self, y) {
                y += 1;
            }
            let mut data = Vec::with_capacity((y - start) * line);
            for row in buffer[start * w..y * w].chunks(w) {
                for &c in row {
                    data.extend_from_slice(&self.convert(c).to_le_bytes()[..self.bytes]);
                }
                data.resize(data.len().next_multiple_of(4), 0);
            }
            self.conn.put_image(
                ImageFormat::Z_PIXMAP,
                self.pixmap,
                self.gc,
                w as u16,
                (y - start) as u16,
                0,
                start as i16,
                0,
                self.depth,
                &data,
            )?;
            let from = (start * scale) as i32;
            self.conn.render_composite(
                PictOp::SRC,
                self.frame,
                x11rb::NONE,
                self.target,
                0,
                from as i16,
                0,
                0,
                left as i16,
                (top + from) as i16,
                (w * scale) as u16,
                ((y - start) * scale) as u16,
            )?;
        }
        self.conn.flush()?;
        self.previous.copy_from_slice(buffer);
        self.redraw = false;
        Ok(())
    }
}

/// The 16x16 and 32x32 icon in the layout of `_NET_WM_ICON`: width, height,
/// ARGB pixels. The files are embedded, so no image library is needed.
pub fn net_wm_icon(small: &[u8], large: &[u8]) -> Vec<u32> {
    let mut out = Vec::with_capacity(2 + 16 * 16 + 2 + 32 * 32);
    for (size, bytes) in [(16, small), (32, large)] {
        out.extend([size, size]);
        out.extend(
            bytes
                .as_chunks::<4>()
                .0
                .iter()
                .map(|b| u32::from_le_bytes(*b)),
        );
    }
    out
}
