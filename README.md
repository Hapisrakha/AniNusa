![AniNusa](docs/banner.svg)

<p align="center">
<a href="https://github.com/Hapisrakha/AniNusa/releases/latest/download/AniNusa.apk"><img src="https://img.shields.io/badge/⬇_Unduh_APK-Android-FFB020?style=for-the-badge" alt="Unduh APK" height="48"></a><br>
<a href="https://github.com/Hapisrakha/AniNusa/releases">Semua versi</a> · <img src="https://img.shields.io/github/v/release/Hapisrakha/AniNusa" alt="versi"> <img src="https://img.shields.io/badge/lisensi-MIT-blue" alt="MIT">
</p>

Aplikasi Android untuk menonton anime dan membaca komik, ditulis dengan **Rust + Dioxus**, berikut server sendiri. Repositori ini **tidak menyertakan konten**; data bawaan hanya contoh. Isi hanya dengan karya yang Anda berhak sebarkan.

<p align="center"><img src="docs/tampilan.png" width="480" alt="Tampilan AniNusa (dirender di browser)"></p>

## Fitur
- Pemutar video dengan ganti server otomatis dan lanjutkan tontonan
- Pembaca komik, unduhan bab untuk offline, buka file dari HP
- Bookmark, nilai bintang, komentar dengan lapor dan blokir
- Tema gelap/terang bergaya kaca

<details><summary><b>📲 Cara memasang</b></summary>

1. Ketuk **Unduh APK** di atas.
2. Izinkan pemasangan dari sumber ini.
3. Ini build uji (debug). Untuk memperbarui, hapus dulu versi lama. Data lokal ikut terhapus.

APK bawaan berjalan dalam **mode demo** tanpa server.
</details>

<details><summary><b>🛠 Menjalankan server dan membangun sendiri</b></summary>

```bash
GOOGLE_CLIENT_ID=... GOOGLE_CLIENT_SECRET=... bash uji-server.sh
```
Untuk APK yang tersambung ke server: tab **Actions → Rilis APK → Run workflow**, isi alamat server.
</details>

<details><summary><b>🧩 Arsitektur</b></summary>

```mermaid
flowchart LR
  A[Aplikasi Android] -->|HTTP| S[Server Rust]
  S --> D[(SQLite)]
  S --> G[Login Google]
  A --> L[File di HP]
```
</details>

## Status
Masih tahap awal. Diuji di desktop; laporkan masalah di HP lewat **Issues**.

## Lisensi
[MIT](LICENSE). Pustaka di `crates/app/vendor` memakai lisensinya masing-masing.
