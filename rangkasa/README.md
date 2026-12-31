# Ruztpi Angkasa (`rangkasa`)

Game tembak pesawat menyamping untuk Raspberry Pi 1 / Zero (ARMv6, Alpine, X11).
Pesawat Anda di kiri, musuh datang dari kanan. Tiap sektor berisi beberapa gelombang lalu satu bos.
Lima latar sektor berulang dengan musuh yang makin kuat.

## Kendali

| Aksi | Keyboard | Mouse atau pena |
|---|---|---|
| Gerak | panah atau WASD | pesawat mengikuti penunjuk |
| Tembak | otomatis (T mematikan, lalu Spasi) | tahan klik |
| Bom | X atau B | klik kanan, atau ketuk `BOM` |
| Jeda | Esc atau P | ketuk tombol jeda |

M suara nyala/mati, F11 layar penuh, F3 tampilkan FPS, F7 ID/EN.

## Hanggar

Koin dari musuh dipakai untuk membeli dan menaikkan:

- **Pesawat:** Kunang (seimbang), Walet (cepat), Badak (kuat), badan pesawat, dan mesin.
- **Senjata:** Blaster, Sebar, Laser, Rudal pengejar.
- **Peluru:** Biasa, Tembus, Ledak, Es (memperlambat).
- **Lainnya:** perisai, pengisian perisai, magnet koin, bom, dan drone teman.

Koin tetap tersimpan walau pesawat hancur. Kemajuan disimpan di `~/.local/share/rangkasa/save.txt`.

## Gambar

Sprite dan latar buatan pemilik proyek. Berkas `assets/*.bin` dan ikon dibuat dari lembar sprite
dengan `assets/convert.py FOLDER` (perlu Pillow).

## Suara

Delapan efek dibuat dengan ElevenLabs (`assets/sounds.py FOLDER` mengubah MP3-nya, perlu ffmpeg).
Diputar lewat `aplay` (paket `alsa-utils`); tanpa itu game tetap jalan tanpa suara.

`rangkasa --bench` mengukur waktu gambar per bingkai tanpa membuka jendela.
