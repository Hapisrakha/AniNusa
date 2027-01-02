// Hapus akun beserta datanya (syarat Google Play: dari aplikasi dan lewat web).
use crate::{auth, internal, Shared};
use axum::{extract::State, http::{HeaderMap, StatusCode}, response::Html};
use rusqlite::Connection;

fn erase(db: &Connection, sub: &str) -> rusqlite::Result<()> {
    let tx = db.unchecked_transaction()?;
    // Urutan mengikuti foreign key; laporan atas komentarnya ikut terhapus (CASCADE).
    for sql in [
        "DELETE FROM reports WHERE sub=?1",
        "DELETE FROM comments WHERE sub=?1",
        "DELETE FROM blocks WHERE sub=?1 OR blocked=?1",
        "DELETE FROM user_reports WHERE sub=?1 OR reported=?1",
        "DELETE FROM ratings WHERE sub=?1",
        "DELETE FROM bookmarks WHERE sub=?1",
        "DELETE FROM history WHERE sub=?1",
        "DELETE FROM positions WHERE sub=?1",
        "DELETE FROM sessions WHERE sub=?1",
        "DELETE FROM passwords WHERE sub=?1",
        "DELETE FROM users WHERE sub=?1",
    ] {
        tx.execute(sql, [sub])?;
    }
    tx.commit()
}

/// Untuk permintaan lewat email. Mengembalikan jumlah akun yang dihapus.
pub fn erase_email(db: &Connection, email: &str) -> rusqlite::Result<usize> {
    let subs = db.prepare("SELECT sub FROM users WHERE lower(email)=lower(?1)")?
        .query_map([email], |r| r.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for sub in &subs {
        erase(db, sub)?;
    }
    Ok(subs.len())
}

pub async fn remove(State(app): State<Shared>, headers: HeaderMap) -> Result<StatusCode, StatusCode> {
    let db = app.db.lock().unwrap();
    let sub = auth::user(&db, &headers)?;
    erase(&db, &sub).map_err(internal)?;
    Ok(StatusCode::NO_CONTENT)
}

// Env NAMA_PENGEMBANG dan ADMIN_EMAIL menimpa nilai bawaan ini.
// Email bawaan hanya untuk ditampilkan; hak admin tetap perlu env ADMIN_EMAIL (lihat comment.rs).
fn developer() -> String {
    std::env::var("NAMA_PENGEMBANG").unwrap_or_else(|_| "Muhammad Hafizh Rakha Fauzi".into())
}

fn contact() -> String {
    std::env::var("ADMIN_EMAIL").unwrap_or_else(|_| "shazora.gaming@gmail.com".into())
}

fn fill(html: &str) -> Html<String> {
    Html(html.replace("{{PENGEMBANG}}", &developer()).replace("{{KONTAK}}", &contact()))
}

pub async fn privacy() -> Html<String> {
    fill(include_str!("../privasi.html"))
}

pub async fn terms() -> Html<String> {
    fill(include_str!("../syarat.html"))
}

pub async fn page() -> Html<String> {
    let (developer, contact) = (developer(), contact());
    Html(format!(
        "<!doctype html><meta charset=utf-8><meta name=viewport content='width=device-width'>\
         <title>Hapus akun AniNusa</title><h1>Hapus akun AniNusa</h1>\
         <p>Pengembang: {developer}</p>\
         <p>Di aplikasi: Home, bagian akun, lalu <b>Hapus akun</b>.</p>\
         <p>Tanpa aplikasi: kirim email berjudul \"Hapus akun\" ke {contact} dari alamat Google yang Anda pakai masuk.</p>\
         <p>Yang dihapus: email, sesi login, bookmark, riwayat, nilai, komentar, laporan, dan daftar blokir.</p>\
         <p>Bila akun diblokir pengelola karena melanggar aturan, emailnya tetap disimpan di daftar akun terblokir.</p>"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hapus_hanya_akun_itu() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(include_str!("../schema.sql")).unwrap();
        db.execute_batch("INSERT INTO users VALUES('a','a@x'),('b','b@x');
            INSERT INTO anime VALUES('j','J','','anime','uji');
            INSERT INTO sessions VALUES('ta','a',0),('tb','b',0);
            INSERT INTO bookmarks VALUES('a','[]'),('b','[]');
            INSERT INTO history VALUES('a','[]'),('b','[]');
            INSERT INTO ratings VALUES('a','j',5),('b','j',4);
            INSERT INTO comments(id,anime_id,sub,body) VALUES(1,'j','a','x'),(2,'j','b','y');
            INSERT INTO reports VALUES(1,'b'),(2,'a');
            INSERT INTO blocks VALUES('a','b'),('b','a');").unwrap();
        assert_eq!(erase_email(&db, "A@x").unwrap(), 1);
        let count = |t: &str| db.query_row(&format!("SELECT count(*) FROM {t}"), [], |r| r.get::<_, i64>(0)).unwrap();
        for t in ["users", "sessions", "bookmarks", "history", "ratings", "comments"] {
            assert_eq!(count(t), 1, "{t}");
        }
        assert_eq!((count("reports"), count("blocks")), (0, 0));
    }
}
