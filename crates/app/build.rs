// Ganti ikon Android bawaan dx dengan logo AniNusa (dx menulis ikonnya sebelum kompilasi ini).
use std::{env, fs, path::Path};

const BG: &str = r##"<vector xmlns:android="http://schemas.android.com/apk/res/android" android:width="108dp" android:height="108dp" android:viewportWidth="108" android:viewportHeight="108">
<path android:fillColor="#FFB020" android:pathData="M0 0H108V108H0Z"/></vector>"##;
const FG: &str = r##"<vector xmlns:android="http://schemas.android.com/apk/res/android" android:width="108dp" android:height="108dp" android:viewportWidth="108" android:viewportHeight="108">
<group android:scaleX="0.7" android:scaleY="0.7" android:translateX="19" android:translateY="19">
<path android:fillColor="#14121F" android:pathData="M50 30C38 22 26 22 18 26V74C28 70 40 71 50 78C60 71 72 70 82 74V26C74 22 62 22 50 30Z"/>
<path android:fillColor="#FFB020" android:pathData="M42 40L64 52L42 64Z"/></group></vector>"##;

fn replace(dir: &Path) -> u32 {
    let mut n = 0;
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            n += replace(&p);
        } else {
            let new = match p.file_name().and_then(|f| f.to_str()) {
                Some("ic_launcher_background.xml") => BG,
                Some("ic_launcher_foreground.xml") => FG,
                _ => continue,
            };
            if fs::write(&p, new).is_ok() { n += 1; }
        }
    }
    n
}

fn main() {
    // Selalu dijalankan: folder Android dibuat ulang oleh dx.
    println!("cargo:rerun-if-changed=selalu-jalankan");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("android") { return; }
    let out = env::var("OUT_DIR").unwrap_or_default();
    let n = Path::new(&out).ancestors().map(|a| a.join("dx")).find(|d| d.is_dir()).map_or(0, |d| replace(&d));
    println!("cargo:warning=ikon AniNusa mengganti {n} berkas");
}
