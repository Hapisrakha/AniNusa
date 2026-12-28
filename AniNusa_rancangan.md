<asumsi>

- Nama sementara: **AniNusa**. Dioxus 0.7, Android 10+ (minSdk 29), iOS 15+.
- Konten hanya dari sumber resmi/berlisensi: YouTube resmi (mis. Muse Indonesia, Ani-One; tanpa unduh), katalog mitra di server sendiri (boleh unduh sesuai lisensi), dan file CBZ/MP4 milik pengguna. AniList untuk metadata (cek syarat pemakaiannya).
</asumsi>

<struktur_proyek>

```
aninusa/
├─ Cargo.toml  Dioxus.toml
├─ crates/
│  ├─ core/       model, trait, logika.rs
│  ├─ data/       cache SQLite
│  ├─ providers/  youtube, licensed, local
│  ├─ download/  auth/  sync/
│  └─ app/        UI Dioxus
└─ server/        axum (Jakarta/Singapura)
```
Cargo.toml utama:
```toml
[workspace]
members = ["crates/*", "server"]
resolver = "2"
[workspace.dependencies]
dioxus = { version = "0.7", features = ["router"] }
tokio = { version = "1", features = ["full"] }
reqwest = { version = "0.12", default-features = false, features = ["json","rustls-tls"] }
serde = { version = "1", features = ["derive"] }
rusqlite = { version = "0.32", features = ["bundled"] }
```
Sub-crate memakai `dep.workspace = true`.
</struktur_proyek>

<wireframe>

Gelap bawaan: latar #14121F, permukaan #221F33, teks #F3F1FA, aksen #FFB020. Font Plus Jakarta Sans. Target sentuh 48dp.
```
HOME                  DETAIL               PLAYER
[Cari          ⚙]     [Poster] Judul       [     video 16:9      ]
[Lanjut nonton >>]    ★8.4  [Bookmark]     Judul, Ep 5
Episode baru          Sinopsis             Server [1] [2] [3]
[▢][▢][▢]             Ep 1  [▶][⬇]         [Sebelum] [Berikut]
Manga|Manhwa|Manhua   Komentar             Komentar
[Home|Cari|Unduhan|Profil]

MANGA READER          PROFILE              SETTINGS
< Bab 12              Akun Google          Tema gelap      (on)
[ halaman,            Riwayat              Notifikasi      (on)
  gulir vertikal ]    Bookmark             Unduh via Wi-Fi (on)
  7/24  [mode]        Sinkronkan sekarang  Kualitas, hapus cache
```
Pencarian lanjutan: genre, tahun, status, negara. Rekomendasi: genre tersering di riwayat.
</wireframe>

<kode_inti>

**Provider (pengganti scraper)**
```rust
pub enum Stream { Hls(Vec<String>), YouTube(String) } // Vec = mirror
#[allow(async_fn_in_trait)]
pub trait Provider {
    async fn stream(&self, episode_id: &str) -> anyhow::Result<Stream>;
}
pub struct Licensed { pub http: reqwest::Client, pub base: String }
impl Provider for Licensed {
    async fn stream(&self, id: &str) -> anyhow::Result<Stream> {
        let urls = self.http.get(format!("{}/episodes/{id}/mirrors", self.base))
            .send().await?.error_for_status()?.json().await?;
        Ok(Stream::Hls(urls))
    }
}
```
**Cache SQLite**
```rust
pub fn open(path: &str) -> rusqlite::Result<rusqlite::Connection> {
    let db = rusqlite::Connection::open(path)?;
    db.execute_batch("CREATE TABLE IF NOT EXISTS progress(
        id TEXT PRIMARY KEY, position INTEGER, updated_at INTEGER, deleted INTEGER)")?;
    Ok(db)
}
```
**Player** (hls.js dibundel untuk Android; iOS HLS bawaan)
```rust
#[component]
fn Player(mirrors: Vec<String>) -> Element {
    let mut now = use_signal(|| 0usize);
    let mut failed = use_signal(Vec::<usize>::new);
    let total = mirrors.len();
    rsx! {
        video { key: "{now}", controls: true, autoplay: true,
            src: mirrors.get(now()).cloned().unwrap_or_default(),
            onerror: move |_| {
                failed.write().push(now());
                let next = next_server(total, now(), &failed.read());
                if let Some(n) = next { now.set(n) }
            }
        }
        for i in 0..total {
            button { onclick: move |_| now.set(i), "Server {i+1}" }
        }
    }
}
```
Contoh di atas memakai `src` langsung; sambungkan hls.js lewat `document::eval`. YouTube memakai iframe embed resmi.

**Download (bisa dilanjutkan; hanya katalog berizin)**
```rust
pub async fn download(http: &reqwest::Client, playlist: reqwest::Url, dir: &std::path::Path)
    -> anyhow::Result<()> {
    tokio::fs::create_dir_all(dir).await?;
    let text = http.get(playlist.clone()).send().await?.error_for_status()?.text().await?;
    let (local, urls) = localize_playlist(&text);
    for (i, u) in urls.iter().enumerate() {
        let file = dir.join(format!("seg{i:05}.ts"));
        if file.exists() { continue; }
        let body = http.get(playlist.join(u)?).send().await?.error_for_status()?.bytes().await?;
        let part = file.with_extension("part");
        tokio::fs::write(&part, body).await?;
        tokio::fs::rename(part, file).await?;
    }
    tokio::fs::write(dir.join("index.m3u8"), local).await?;
    Ok(())
}
```
Hanya untuk playlist media TS tanpa enkripsi (bukan master/fMP4/DRM).

**Login Google** (lewat backend; client secret tetap di server)
```rust
// deps: rand 0.8, sha2, base64 0.22
pub fn login_url(api: &str) -> (String, String) {
    use base64::{engine::general_purpose::URL_SAFE_NO_PAD as B64, Engine};
    use sha2::{Digest, Sha256};
    let verifier = B64.encode(rand::random::<[u8; 32]>());
    let challenge = B64.encode(Sha256::digest(verifier.as_bytes()));
    (format!("{api}/auth/google/start?challenge={challenge}"), verifier)
}
```
Alur: buka browser sistem → backend menjalankan OAuth (scope `openid email drive.appdata`) → kembali lewat App Link dengan kode sekali pakai → app menukar kode + verifier. Handler server dan jembatan deep link belum ditulis.

**Sinkronisasi Drive**
```rust
pub async fn pull(http: &reqwest::Client, token: &str, file_id: &str) -> reqwest::Result<String> {
    http.get(format!("https://www.googleapis.com/drive/v3/files/{file_id}?alt=media"))
        .bearer_auth(token).send().await?.error_for_status()?.text().await
}
pub async fn push(http: &reqwest::Client, token: &str, file_id: &str, json: String) -> reqwest::Result<()> {
    http.patch(format!("https://www.googleapis.com/upload/drive/v3/files/{file_id}?uploadType=media"))
        .bearer_auth(token).body(json).send().await?.error_for_status()?;
    Ok(())
}
```
Urutan: pull → `merge` → push. File awal dibuat di `appDataFolder`.

Komentar/rating: endpoint di server + moderasi. Notifikasi: FCM/APNs dari server.
</kode_inti>

<pengujian>

- Unit (lulus 3/3 untuk logika.rs): `rustc --edition 2021 --test logika.rs -o t && ./t`
- Integrasi: `cargo test --workspace`, mock HTTP dengan `wiremock` (401, 404, putus di tengah unduhan).
- UI di emulator API 29 dan terbaru (Maestro): buka detail → putar → ganti server → rotasi → mode pesawat → putar unduhan.
</pengujian>

<bug_dan_solusi>

| Potensi bug | Solusi |
|---|---|
| Posisi hilang saat app ditutup | Simpan tiap 10 detik dan saat pause |
| Unduhan mati di latar belakang | WorkManager / foreground service via JNI |
| Jam HP salah, merge keliru | Pakai waktu server |
| URL mirror kedaluwarsa | Ambil ulang daftar sebelum failover habis |
| Reader kehabisan memori | Lazy load, muat ±3 halaman |
| Token bocor | Simpan di Keystore/Keychain |
</bug_dan_solusi>

<kompilasi>

Android (perlu JDK, Android SDK + NDK, `ANDROID_HOME`, `ANDROID_NDK_HOME`):
```bash
cargo install dioxus-cli
rustup target add aarch64-linux-android x86_64-linux-android
cd crates/app
dx serve --platform android
dx bundle --platform android --release
```
Tanda tangani APK dengan `apksigner`. iOS (wajib macOS + Xcode + akun Apple Developer):
```bash
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
dx serve --platform ios
dx bundle --platform ios --release
```
</kompilasi>
