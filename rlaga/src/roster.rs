//! Who fights: strengths, moves and the words of the story.

use ruztpi_common::lang::Lang;

/// The close-range move that belongs to one fighter only.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Special {
    /// Rises with the fist; beats jumpers.
    Uppercut,
    /// Turning kick that hits on both sides, twice.
    Spin,
    /// Shoulder charge over a long distance.
    Dash,
    /// Shakes the floor; only a jump avoids it.
    Quake,
    /// Many quick punches.
    Flurry,
    /// Low; only a crouching guard stops it.
    Slide,
    /// Leaps with the claws and poisons.
    Pounce,
    /// Comes out behind the opponent.
    Vanish,
}

/// One step of a command, seen from the fighter.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Step {
    Down,
    Forward,
    Back,
}

/// The button that ends a command.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Button {
    Heavy,
    Special,
    Shot,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Element {
    Fire,
    Water,
    Wind,
    Earth,
    Lightning,
    Ice,
    Poison,
    Shadow,
}

pub struct Kind {
    pub name: &'static str,
    pub element: Element,
    pub special: Special,
    /// Pixels per tick.
    pub speed: f32,
    pub health: f32,
    /// Damage of every punch and kick is multiplied by this.
    pub strength: f32,
    /// Reach of the heavy blow.
    pub reach: f32,
    pub color: u32,
    move_name: (&'static str, &'static str),
    shot_name: (&'static str, &'static str),
}

impl Element {
    /// Two taps and a button that call up the element's great move.
    pub fn command(self) -> ([Step; 2], Button) {
        use Step::{Back, Down, Forward};
        match self {
            Element::Fire => ([Down, Forward], Button::Shot),
            Element::Water => ([Back, Forward], Button::Shot),
            Element::Wind => ([Forward, Forward], Button::Shot),
            Element::Earth => ([Down, Down], Button::Heavy),
            Element::Lightning => ([Down, Down], Button::Shot),
            Element::Ice => ([Down, Back], Button::Shot),
            Element::Poison => ([Back, Back], Button::Shot),
            Element::Shadow => ([Forward, Back], Button::Special),
        }
    }

    /// The command in words, for the given player's keys (0 or 1).
    pub fn command_text(self, player: usize, lang: Lang) -> String {
        let (steps, button) = self.command();
        let word = |s: Step| match s {
            Step::Down => lang.pick("BAWAH", "DOWN"),
            Step::Forward => lang.pick("MAJU", "FWD"),
            Step::Back => lang.pick("MUNDUR", "BACK"),
        };
        let key = match button {
            Button::Heavy => ["G", "L"],
            Button::Special => ["R", "I"],
            Button::Shot => ["T", "O"],
        }[player];
        format!("{} {} {key}", word(steps[0]), word(steps[1]))
    }

    pub fn great_name(self, lang: Lang) -> &'static str {
        let (id, en) = match self {
            Element::Fire => ("LAUTAN API", "SEA OF FIRE"),
            Element::Water => ("TIGA GELOMBANG", "THREE WAVES"),
            Element::Wind => ("PUTING BELIUNG", "WHIRLWIND"),
            Element::Earth => ("PILAR BUMI", "EARTH PILLARS"),
            Element::Lightning => ("LIMA PETIR", "FIVE BOLTS"),
            Element::Ice => ("BADAI SALJU", "BLIZZARD"),
            Element::Poison => ("KABUT RACUN", "POISON MIST"),
            Element::Shadow => ("TIGA BAYANGAN", "THREE SHADOWS"),
        };
        lang.pick(id, en)
    }
}

impl Kind {
    pub fn move_name(&self, lang: Lang) -> &'static str {
        lang.pick(self.move_name.0, self.move_name.1)
    }

    pub fn shot_name(&self, lang: Lang) -> &'static str {
        lang.pick(self.shot_name.0, self.shot_name.1)
    }
}

pub const COUNT: usize = 8;
/// Fighters that can lead the story.
pub const HEROES: usize = 2;
/// Fights in the story: five opponents and the boss.
pub const STAGES: usize = COUNT - HEROES;

pub static ROSTER: [Kind; COUNT] = [
    Kind {
        name: "BARA",
        element: Element::Fire,
        special: Special::Uppercut,
        speed: 3.4,
        health: 104.0,
        strength: 1.12,
        reach: 48.0,
        color: 0xf2652a,
        move_name: ("PUKULAN NAIK", "UPPERCUT"),
        shot_name: ("BOLA API", "FIREBALL"),
    },
    Kind {
        name: "TIRTA",
        element: Element::Water,
        special: Special::Spin,
        speed: 3.7,
        health: 102.0,
        strength: 1.21,
        reach: 52.0,
        color: 0x3f9cf0,
        move_name: ("TENDANGAN PUTAR", "SPINNING KICK"),
        shot_name: ("OMBAK", "WAVE"),
    },
    Kind {
        name: "BAYU",
        element: Element::Wind,
        special: Special::Dash,
        speed: 4.2,
        health: 98.0,
        strength: 1.1,
        reach: 42.0,
        color: 0x8fe0b0,
        move_name: ("TERJANG", "SHOULDER DASH"),
        shot_name: ("BILAH ANGIN", "WIND BLADE"),
    },
    Kind {
        name: "GEMPA",
        element: Element::Earth,
        special: Special::Quake,
        speed: 2.5,
        health: 110.0,
        strength: 1.05,
        reach: 46.0,
        color: 0xb9803f,
        move_name: ("HANTAM BUMI", "GROUND SLAM"),
        shot_name: ("LEMPAR BATU", "BOULDER"),
    },
    Kind {
        name: "KILAT",
        element: Element::Lightning,
        special: Special::Flurry,
        speed: 3.9,
        health: 98.0,
        strength: 1.05,
        reach: 44.0,
        color: 0xffdf3a,
        move_name: ("PUKULAN BERUNTUN", "RAPID PUNCHES"),
        shot_name: ("PETIR", "LIGHTNING"),
    },
    Kind {
        name: "SALJU",
        element: Element::Ice,
        special: Special::Slide,
        speed: 3.3,
        health: 96.0,
        strength: 0.93,
        reach: 54.0,
        color: 0xbfe8ff,
        move_name: ("SAPUAN MELUNCUR", "LOW SLIDE"),
        shot_name: ("TOMBAK ES", "ICE SPEAR"),
    },
    Kind {
        name: "RACUN",
        element: Element::Poison,
        special: Special::Pounce,
        speed: 3.6,
        health: 94.0,
        strength: 0.95,
        reach: 46.0,
        color: 0x7bd13c,
        move_name: ("CAKAR MENERKAM", "CLAW POUNCE"),
        shot_name: ("BOTOL RACUN", "POISON FLASK"),
    },
    Kind {
        name: "KELAM",
        element: Element::Shadow,
        special: Special::Vanish,
        speed: 3.2,
        health: 100.0,
        strength: 0.84,
        reach: 50.0,
        color: 0xa04cf0,
        move_name: ("MUNCUL DARI BELAKANG", "SHADOW STEP"),
        shot_name: ("BOLA BAYANGAN", "SHADOW ORB"),
    },
];

/// Name of the arena of each stage.
pub fn arena(stage: usize, lang: Lang) -> &'static str {
    const NAMES: [(&str, &str); STAGES] = [
        ("KUIL TEBING", "CLIFF TEMPLE"),
        ("NGARAI BATU", "STONE CANYON"),
        ("ATAP KOTA", "CITY ROOFTOP"),
        ("DANAU BEKU", "FROZEN LAKE"),
        ("RAWA KABUT", "MISTY SWAMP"),
        ("BALAIRUNG KELAM", "DARK THRONE HALL"),
    ];
    lang.pick(NAMES[stage].0, NAMES[stage].1)
}

type Words = [(&'static str, &'static str); 2];

/// What is told before each fight.
pub fn story(stage: usize, lang: Lang) -> [&'static str; 2] {
    const LINES: [Words; STAGES] = [
        [
            (
                "KELAM MENCURI INTI SEMUA ELEMEN.",
                "KELAM STOLE THE CORE OF ALL ELEMENTS.",
            ),
            (
                "BAYU MENJAGA JALAN KE SARANGNYA.",
                "BAYU GUARDS THE ROAD TO HIS LAIR.",
            ),
        ],
        [
            (
                "BAYU SADAR DAN MENUNJUK KE NGARAI.",
                "BAYU WAKES AND POINTS TO THE CANYON.",
            ),
            (
                "GEMPA: TANAH INI TIDAK AKAN KAU LEWATI!",
                "GEMPA: YOU SHALL NOT CROSS MY LAND!",
            ),
        ],
        [
            (
                "GEMPA BEBAS DARI PENGARUH BAYANGAN.",
                "GEMPA IS FREE OF THE SHADOW.",
            ),
            (
                "KILAT: KEDIP SEKALI DAN KAU KALAH.",
                "KILAT: BLINK ONCE AND YOU LOSE.",
            ),
        ],
        [
            (
                "KOTA TERANG LAGI. JALAN MENUJU UTARA.",
                "THE CITY IS LIT AGAIN. ON TO THE NORTH.",
            ),
            (
                "SALJU: DI SINI SEMUA MEMBEKU, KAU JUGA.",
                "SALJU: ALL FREEZES HERE. SO WILL YOU.",
            ),
        ],
        [
            (
                "SALJU MEMBERI PETA MENUJU RAWA.",
                "SALJU HANDS YOU A MAP TO THE SWAMP.",
            ),
            (
                "RACUN: SATU GORESAN SUDAH CUKUP.",
                "RACUN: ONE SCRATCH IS ENOUGH.",
            ),
        ],
        [
            (
                "LIMA PENJAGA BEBAS. TINGGAL SATU.",
                "FIVE GUARDIANS ARE FREE. ONE REMAINS.",
            ),
            (
                "KELAM: INTI ITU MILIKKU. DATANGLAH!",
                "KELAM: THE CORE IS MINE. COME!",
            ),
        ],
    ];
    LINES[stage].map(|(id, en)| lang.pick(id, en))
}

pub fn ending(hero: usize, lang: Lang) -> [&'static str; 4] {
    let last = [
        (
            "API BARA KINI MENGHANGATKAN SEMUA NEGERI.",
            "THE FIRE OF BARA NOW WARMS EVERY LAND.",
        ),
        (
            "AIR TIRTA KEMBALI MENGALIR KE SEMUA NEGERI.",
            "THE WATER OF TIRTA FLOWS TO EVERY LAND AGAIN.",
        ),
    ][hero];
    [
        (
            "KELAM TUMBANG DAN BAYANGANNYA PUDAR.",
            "KELAM FALLS AND HIS SHADOW FADES.",
        ),
        (
            "INTI ELEMEN KEMBALI KE TEMPATNYA.",
            "THE CORE RETURNS TO ITS PLACE.",
        ),
        (
            "LIMA PENJAGA PULANG SEBAGAI SAHABAT.",
            "FIVE GUARDIANS GO HOME AS FRIENDS.",
        ),
        last,
    ]
    .map(|(id, en)| lang.pick(id, en))
}
