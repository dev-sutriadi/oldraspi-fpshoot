# Ruztpi Arena (`rarena`)

Game bergaya FPS untuk melatih mouse dan keyboard di Raspberry Pi 1 / Zero (ARMv6, Alpine, X11).
Bagian dari [Ruztpi OS](https://github.com/sutriadi/ruztpi-os).

## Latihan (FPS)

| Misi | Yang dilatih |
|---|---|
| 1. Bidik | mengarahkan mouse dan klik: 25 sasaran |
| 2. Jelajah | WASD sambil menoleh, Shift lari, E buka pintu: 8 suar di labirin |
| 3. Lacak | mengikuti sasaran bergerak sambil menahan klik: 8 dron |
| 4. Tombol | ganti senjata (1 dan 2) sesuai warna, R isi peluru: 20 dron |
| 5. Arena | semuanya sekaligus, menghindar ke samping: 5 gelombang |

Tiap misi memberi 1 sampai 3 bintang, nilai, dan satu saran. Rekor disimpan di `~/.local/share/rarena/save.txt`.

## Berburu hewan berbisa (2D)

Tekan **BERBURU** di menu. Geser mouse ke kiri atau kanan untuk melihat ke sepanjang arena, klik untuk menembak.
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

**Kendali:** WASD (atau panah), Shift, mouse, klik kiri, R, E, 1, 2, Esc (jeda).
Kepekaan mouse diatur di menu atau layar jeda. F11 layar penuh, F2 mode hemat, F3 tampilkan FPS, F7 ID/EN.

## Membangun

```sh
cargo test
rustup target add arm-unknown-linux-musleabihf
sh armv6/build-armv6-musl.sh
```

`rarena --bench` mengukur waktu gambar per bingkai tanpa membuka jendela.
