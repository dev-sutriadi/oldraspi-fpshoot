# Ruztpi Shoot (`rshoot`)

Game tembak 2D untuk Raspberry Pi 1 / Zero (ARMv6, Alpine, X11): tembak hewan berbisa, biarkan yang lain.

Arahkan pena drawing pad atau mouse; pandangan bergeser ke kiri atau kanan mengikutinya. Ketuk atau klik untuk menembak; tahan untuk menembak beruntun, dua peluru per detik.
Tahan Shift untuk mengunci pandangan.
Lingkaran bidik adalah penunjuk X itu sendiri, jadi geraknya tidak menunggu gambar game.
Hewan berbisa muncul dari balik pohon, semak, atau batu: +100, atau +150 bila cepat.
Hewan dilindungi jangan ditembak (-150), ternak dan hewan pantai kecil juga jangan (-100). Satu ronde 60 detik, 6 peluru.
Isi ulang tidak otomatis: klik kanan, tekan R, atau ketuk gambar peluru. Jeda: ketuk tombol jeda atau tekan Esc.
Panah di tepi layar menandai hewan yang muncul di luar pandangan.

| Latar | Tembak | Jangan ditembak |
|---|---|---|
| Sabana | kobra, kalajengking, tawon | harimau, badak |
| Hutan hujan | viper, kobra, tawon | orangutan, rangkong |
| Gurun batu | kalajengking, kobra, viper | badak, harimau |
| Pantai | ikan singa, kalajengking, tawon | penyu, pinguin, kepiting, kelomang, camar |
| Desa | kobra, viper, tawon | sapi, kambing, domba, ayam, babi |

Bintang: 1000, 2500, dan 4000 nilai (bintang ketiga: paling banyak 1 salah tembak).
Rekor disimpan di `~/.local/share/rshoot/save.txt`.

**Kendali:** pena atau mouse, klik kanan, R, Shift, Esc, F11 layar penuh, F3 tampilkan FPS, F7 ID/EN.

## Gambar

Berkas `assets/*.bin` dibuat dari lembar sprite pemilik proyek dengan `assets/convert.py FOLDER` (perlu Pillow).
