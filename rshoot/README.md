# Ruztpi Shoot (`rshoot`)

Game tembak 2D untuk Raspberry Pi 1 / Zero (ARMv6, Alpine, X11): tembak hewan berbisa, biarkan yang dilindungi.

Geser mouse ke kiri atau kanan untuk melihat ke sepanjang arena, klik untuk menembak.
Hewan berbisa muncul dari balik semak, pohon, kaktus, atau batu: +100, atau +150 bila cepat.
Hewan dilindungi jangan ditembak: -150. Satu ronde 60 detik, 6 peluru, R isi ulang.
Panah di tepi layar menandai hewan yang muncul di luar pandangan.

| Latar | Tembak | Dilindungi |
|---|---|---|
| Hutan hujan | viper, tarantula, katak panah | orangutan, rangkong |
| Semak belukar | kobra, kelabang, tarantula | trenggiling, cenderawasih |
| Gurun pasir | ular derik, kalajengking, tarantula | rubah fennec, kura-kura |
| Rawa | welang, kobra, katak panah | bekantan, rangkong |
| Gunung berbatu | viper, kalajengking, kelabang | elang jawa, trenggiling |

Bintang: 1000, 2500, dan 4000 nilai (bintang ketiga: paling banyak 1 hewan dilindungi kena).
Rekor disimpan di `~/.local/share/rshoot/save.txt`.

**Kendali:** mouse, klik kiri, R, Esc (jeda), F11 layar penuh, F3 tampilkan FPS, F7 ID/EN.
