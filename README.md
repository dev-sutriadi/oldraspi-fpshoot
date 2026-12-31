# Ruztpi Arena (`rarena`)

Game bergaya FPS untuk melatih mouse dan keyboard di Raspberry Pi 1 / Zero (ARMv6, Alpine, X11).
Bagian dari [Ruztpi OS](https://github.com/sutriadi/ruztpi-os).

| Misi | Yang dilatih |
|---|---|
| 1. Bidik | mengarahkan mouse dan klik: 25 sasaran |
| 2. Jelajah | WASD sambil menoleh, Shift lari, E buka pintu: 8 suar di labirin |
| 3. Lacak | mengikuti sasaran bergerak sambil menahan klik: 8 dron |
| 4. Tombol | ganti senjata (1 dan 2) sesuai warna, R isi peluru: 20 dron |
| 5. Arena | semuanya sekaligus, menghindar ke samping: 5 gelombang |

Tiap misi memberi 1 sampai 3 bintang, nilai, dan satu saran. Rekor disimpan di `~/.local/share/rarena/save.txt`.

**Kendali:** WASD (atau panah), Shift, mouse, klik kiri, R, E, 1, 2, Esc (jeda).
Kepekaan mouse diatur di menu atau layar jeda. F11 layar penuh, F2 mode hemat, F3 tampilkan FPS, F7 ID/EN.

Repo ini juga memuat tiga game 2D sebagai program terpisah: [`rshoot`](rshoot/README.md) (berburu hewan berbisa),
[`rangkasa`](rangkasa/README.md) (tembak pesawat angkasa), dan [`rlaga`](rlaga/README.md) (fighting satu atau dua pemain).

## Membangun

```sh
cargo test
rustup target add arm-unknown-linux-musleabihf
sh armv6/build-armv6-musl.sh
```

`rarena --bench` mengukur waktu gambar per bingkai tanpa membuka jendela.
