# Ruztpi Laga (`rlaga`)

Game fighting satu lawan satu untuk Raspberry Pi 1 / Zero (ARMv6, Alpine, X11).

- **Perjalanan:** pilih Bara (pria) atau Tirta (wanita) dan kesulitan mudah, sedang, atau sulit,
  lalu hadapi lima penjaga dan bosnya, Kelam. Kemajuan tersimpan di `~/.local/share/rlaga/save.txt`.
- **Dua pemain:** berbagi satu kibor, bebas memilih dari delapan petarung.

Menang dua ronde memenangkan pertarungan. Satu ronde 60 detik.

## Kendali

| Aksi | Pemain 1 | Pemain 2 |
|---|---|---|
| Gerak, lompat, jongkok | A D, W, S | panah |
| Pukulan cepat | F | K atau numpad 1 |
| Pukulan keras | G | L atau numpad 2 |
| Jurus khas | R | I atau numpad 4 |
| Serangan elemen | T | O atau numpad 5 |

Tangkis dengan menahan arah menjauhi lawan. Dalam mode perjalanan kedua set tombol bisa dipakai.
Esc jeda, M suara nyala/mati, F11 layar penuh, F3 tampilkan FPS, F7 ID/EN.
Sebagian kibor murah tidak membaca banyak tombol sekaligus; bila tombol pemain 2 macet, coba numpad.

## Jurus besar

Ketuk dua arah satu per satu lalu tombolnya, dalam kurang dari satu detik. Maju dan mundur dilihat dari arah
petarung. Perlu energi melewati garis putih pada bilah energi. Tombol di bawah untuk pemain 1; pemain 2 memakai
L (keras), I (khas), dan O (elemen).

| Petarung | Jurus | Kombinasi | Cara menghindar |
|---|---|---|---|
| Bara | lautan api di lantai sekitar lawan | bawah, maju, T | keluar dari api |
| Tirta | tiga gulungan ombak | mundur, maju, T | lompat atau tangkis |
| Bayu | puting beliung yang menghampiri dan menghajar bertubi-tubi | maju, maju, T | lompat atau tangkis |
| Gempa | pilar batu dari bawah tanah, tiga kali | bawah, bawah, G | pindah saat tanah retak |
| Kilat | petir lima kali | bawah, bawah, T | pindah setelah tandanya muncul |
| Salju | badai salju yang membekukan | bawah, mundur, T | tangkis |
| Racun | kabut racun yang menyelimuti lawan | mundur, mundur, T | keluar dari kabut |
| Kelam | menghilang lalu menyerang tiga kali | maju, mundur, R | tangkis |

Gambar jurus besar dari lembar `jurus-tegak.png` dan `jurus-lebar.png` buatan pemilik proyek.

## Perisai

Bawah, bawah, lalu tombol khas (R, atau I untuk pemain 2). Memakai 35 energi.

| Petarung | Perisai | Yang terjadi |
|---|---|---|
| Bara | tembok api | membakar yang melintas; padam oleh air |
| Tirta | gelembung air | memadamkan api; petir menyetrum pemakainya, es membekukannya |
| Bayu | pusaran angin | menahan api kecil; ditembus api besar dan batu |
| Gempa | tembok batu | tidak bisa dilewati kecuali dengan lompatan; menyerap petir |
| Kilat | bola petir | menyetrum penyerang; ombak membuatnya menyetrum pemakainya |
| Salju | kubah es | membekukan sebentar yang memukul |
| Racun | tembok asap | meracuni yang melintas; api membuatnya meledak, angin menyapunya |
| Kelam | tak terlihat | hilang dari layar sampai menyerang atau terkena |

Gambar perisai dan benturan dari lembar `perisai-bulat.png`, `perisai-tembok.png`, dan `reaksi.png` buatan
pemilik proyek.

## Suara

Dua puluh sembilan efek, termasuk satu untuk tiap jurus besar, dibuat dengan ElevenLabs (`assets/sounds.py FOLDER` mengubah MP3-nya, perlu ffmpeg).
Diputar lewat `aplay` (paket `alsa-utils`); tanpa itu game tetap jalan tanpa suara.

## Petarung

| Nama | Elemen | Jurus khas | Serangan jarak jauh |
|---|---|---|---|
| Bara | api | pukulan naik, menjatuhkan pelompat | bola api, lurus dan kuat |
| Tirta | air | tendangan putar, kena dua sisi | ombak rendah, mendorong jauh |
| Bayu | angin | terjang jarak jauh | bilah yang berbalik |
| Gempa | tanah | hantam bumi, hindari dengan melompat | batu melengkung, menjatuhkan |
| Kilat | petir | pukulan beruntun | petir tercepat, membuat kaku |
| Salju | es | sapuan rendah, tangkis sambil jongkok | tombak yang membekukan |
| Racun | racun | cakar menerkam, meracuni | botol racun |
| Kelam | bayangan | muncul dari belakang lawan | bola yang mengejar |

Jurus khas dan serangan elemen memakai energi (bilah biru), yang terisi sendiri dan bertambah saat pukulan kena.

Sprite dan arena buatan pemilik proyek. Berkas `assets/*.bin` dan ikon dibuat dari lembar sprite
dengan `assets/convert.py FOLDER` (perlu Pillow). `rlaga --bench` mengukur waktu gambar per bingkai.
