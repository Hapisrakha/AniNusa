use crate::{auth, internal, Shared};
use axum::{extract::{Path, State}, http::{HeaderMap, StatusCode}, Json};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;

const HIDE_AT: u32 = 3; // jumlah laporan sampai komentar disembunyikan

#[derive(Serialize)]
pub struct Comment { id: i64, author: String, body: String, mine: bool, can_delete: bool }

// Admin (env ADMIN_EMAIL) melihat komentar tersembunyi dan boleh menghapus semuanya.
fn is_admin(db: &Connection, sub: &str) -> rusqlite::Result<bool> {
    let Ok(email) = std::env::var("ADMIN_EMAIL") else { return Ok(false) };
    db.query_row("SELECT 1 FROM users WHERE sub=?1 AND email=?2", [sub, &email], |_| Ok(()))
        .optional().map(|r| r.is_some())
}

fn read(db: &Connection, anime: &str, me: Option<&str>) -> rusqlite::Result<Vec<Comment>> {
    let admin = match me { Some(s) => is_admin(db, s)?, None => false };
    let mut st = db.prepare(
        "SELECT c.id, u.email, c.body, c.sub FROM comments c JOIN users u ON u.sub=c.sub
         WHERE c.anime_id=?1 AND (?2 OR (SELECT count(*) FROM reports r WHERE r.comment_id=c.id) < ?3)
           AND c.sub NOT IN (SELECT blocked FROM blocks WHERE sub=?4)
         ORDER BY c.id DESC LIMIT 50")?;
    let rows = st.query_map(params![anime, admin, HIDE_AT, me], |r| {
        let email: String = r.get(1)?;
        let sub: String = r.get(3)?;
        let mine = me == Some(sub.as_str());
        // Email penuh tidak pernah dikirim ke pengguna lain.
        let author = format!("{}***", email.chars().take(2).collect::<String>());
        Ok(Comment { id: r.get(0)?, author, body: r.get(2)?, mine, can_delete: mine || admin })
    })?;
    rows.collect()
}

fn store(db: &Connection, anime: &str, sub: &str, body: &str) -> Result<(), StatusCode> {
    let body = body.trim();
    if body.is_empty() || body.chars().count() > 500 { return Err(StatusCode::BAD_REQUEST); }
    db.query_row("SELECT 1 FROM anime WHERE id=?1", [anime], |_| Ok(()))
        .optional().map_err(internal)?.ok_or(StatusCode::NOT_FOUND)?;
    let banned: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM banned b JOIN users u ON lower(u.email)=b.email WHERE u.sub=?1)",
        [sub], |r| r.get(0)).map_err(internal)?;
    if banned { return Err(StatusCode::FORBIDDEN); }
    let recent: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM comments WHERE sub=?1 AND created_at > unixepoch() - 30)",
        [sub], |r| r.get(0)).map_err(internal)?;
    if recent { return Err(StatusCode::TOO_MANY_REQUESTS); }
    db.execute("INSERT INTO comments(anime_id, sub, body) VALUES(?1, ?2, ?3)", [anime, sub, body])
        .map_err(internal)?;
    Ok(())
}

fn delete(db: &Connection, id: i64, sub: &str) -> Result<(), StatusCode> {
    let admin = is_admin(db, sub).map_err(internal)?;
    let n = db.execute("DELETE FROM comments WHERE id=?1 AND (sub=?2 OR ?3)", params![id, sub, admin])
        .map_err(internal)?;
    if n == 0 { return Err(StatusCode::NOT_FOUND); }
    Ok(())
}

// Satu laporan per akun; komentar sendiri tidak bisa dilaporkan.
fn flag(db: &Connection, id: i64, sub: &str) -> Result<(), StatusCode> {
    db.query_row("SELECT 1 FROM comments WHERE id=?1 AND sub<>?2", params![id, sub], |_| Ok(()))
        .optional().map_err(internal)?.ok_or(StatusCode::NOT_FOUND)?;
    db.execute("INSERT OR IGNORE INTO reports VALUES(?1, ?2)", params![id, sub]).map_err(internal)?;
    Ok(())
}

pub async fn list(State(app): State<Shared>, Path(id): Path<String>, headers: HeaderMap)
    -> Result<Json<Vec<Comment>>, StatusCode> {
    let db = app.db.lock().unwrap();
    let me = auth::user(&db, &headers).ok();
    read(&db, &id, me.as_deref()).map(Json).map_err(internal)
}

pub async fn add(State(app): State<Shared>, Path(id): Path<String>, headers: HeaderMap, Json(body): Json<String>)
    -> Result<StatusCode, StatusCode> {
    let db = app.db.lock().unwrap();
    let sub = auth::user(&db, &headers)?;
    store(&db, &id, &sub, &body)?;
    Ok(StatusCode::CREATED)
}

pub async fn remove(State(app): State<Shared>, Path(id): Path<i64>, headers: HeaderMap)
    -> Result<StatusCode, StatusCode> {
    let db = app.db.lock().unwrap();
    let sub = auth::user(&db, &headers)?;
    delete(&db, id, &sub)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn report(State(app): State<Shared>, Path(id): Path<i64>, headers: HeaderMap)
    -> Result<StatusCode, StatusCode> {
    let db = app.db.lock().unwrap();
    let sub = auth::user(&db, &headers)?;
    flag(&db, id, &sub)?;
    Ok(StatusCode::NO_CONTENT)
}

// Blokir penulis sebuah komentar; id akun orang lain tidak pernah dikirim ke aplikasi.
fn block(db: &Connection, id: i64, sub: &str) -> Result<(), StatusCode> {
    let n = db.execute("INSERT OR IGNORE INTO blocks SELECT ?2, sub FROM comments WHERE id=?1 AND sub<>?2",
        params![id, sub]).map_err(internal)?;
    if n == 0 { return Err(StatusCode::NOT_FOUND); }
    Ok(())
}

pub async fn block_author(State(app): State<Shared>, Path(id): Path<i64>, headers: HeaderMap)
    -> Result<StatusCode, StatusCode> {
    let db = app.db.lock().unwrap();
    let sub = auth::user(&db, &headers)?;
    block(&db, id, &sub)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn unblock_all(State(app): State<Shared>, headers: HeaderMap) -> Result<StatusCode, StatusCode> {
    let db = app.db.lock().unwrap();
    let sub = auth::user(&db, &headers)?;
    db.execute("DELETE FROM blocks WHERE sub=?1", [&sub]).map_err(internal)?;
    Ok(StatusCode::NO_CONTENT)
}

// Laporkan penulis sebuah komentar; isi komentarnya disimpan sebagai bukti untuk pengelola.
fn flag_author(db: &Connection, id: i64, sub: &str) -> Result<(), StatusCode> {
    db.query_row("SELECT 1 FROM comments WHERE id=?1 AND sub<>?2", params![id, sub], |_| Ok(()))
        .optional().map_err(internal)?.ok_or(StatusCode::NOT_FOUND)?;
    db.execute("INSERT OR IGNORE INTO user_reports SELECT ?2, sub, body FROM comments WHERE id=?1", params![id, sub])
        .map_err(internal)?;
    Ok(())
}

pub async fn report_author(State(app): State<Shared>, Path(id): Path<i64>, headers: HeaderMap)
    -> Result<StatusCode, StatusCode> {
    let db = app.db.lock().unwrap();
    let sub = auth::user(&db, &headers)?;
    flag_author(&db, id, &sub)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn has_blocks(State(app): State<Shared>, headers: HeaderMap) -> Result<Json<bool>, StatusCode> {
    let db = app.db.lock().unwrap();
    let sub = auth::user(&db, &headers)?;
    db.query_row("SELECT EXISTS(SELECT 1 FROM blocks WHERE sub=?1)", [&sub], |r| r.get(0))
        .map(Json).map_err(internal)
}

#[cfg(test)]
mod tests {
    #[test]
    fn lapor_pengguna() {
        let db = super::Connection::open_in_memory().unwrap();
        db.execute_batch(include_str!("../schema.sql")).unwrap();
        db.execute_batch("INSERT INTO users VALUES('a','a@x'),('b','b@x');
            INSERT INTO anime VALUES('j','J','','anime','uji');
            INSERT INTO comments(id, anime_id, sub, body) VALUES(1,'j','a','halo');").unwrap();
        assert_eq!(super::flag_author(&db, 1, "a"), Err(super::StatusCode::NOT_FOUND));
        super::flag_author(&db, 1, "b").unwrap();
        super::flag_author(&db, 1, "b").unwrap();
        assert_eq!(crate::moderation::reported_users(&db).unwrap().len(), 1);
    }

    use super::*;

    #[test]
    fn akun_diblokir_pengelola() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(include_str!("../schema.sql")).unwrap();
        db.execute_batch("INSERT INTO users VALUES('a','A@x');
            INSERT INTO anime VALUES('j','J','','anime','uji');").unwrap();
        store(&db, "j", "a", "halo").unwrap();
        assert_eq!(crate::moderation::ban(&db, "a@X").unwrap(), 1);
        assert_eq!(store(&db, "j", "a", "lagi"), Err(StatusCode::FORBIDDEN));
        assert_eq!(crate::moderation::unban(&db, "a@x").unwrap(), 1);
        store(&db, "j", "a", "lagi").unwrap();
    }

    #[test]
    fn blokir_penulis() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(include_str!("../schema.sql")).unwrap();
        db.execute_batch("INSERT INTO users VALUES('a','a@x'),('b','b@x');
            INSERT INTO anime VALUES('j','J','','anime','uji');").unwrap();
        store(&db, "j", "a", "halo").unwrap();
        let id = read(&db, "j", Some("b")).unwrap()[0].id;
        assert_eq!(block(&db, id, "a"), Err(StatusCode::NOT_FOUND));
        block(&db, id, "b").unwrap();
        assert!(read(&db, "j", Some("b")).unwrap().is_empty());
        assert_eq!(read(&db, "j", None).unwrap().len(), 1);
    }

    #[test]
    fn lapor_dan_hapus() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(include_str!("../schema.sql")).unwrap();
        db.execute_batch("INSERT INTO users VALUES('a','a@x'),('b','b@x'),('c','c@x'),('d','d@x');
            INSERT INTO anime VALUES('j','J','','anime','uji');").unwrap();
        store(&db, "j", "a", " halo ").unwrap();
        assert_eq!(store(&db, "j", "a", "lagi"), Err(StatusCode::TOO_MANY_REQUESTS));
        let id = read(&db, "j", None).unwrap()[0].id;
        assert_eq!(flag(&db, id, "a"), Err(StatusCode::NOT_FOUND));
        assert_eq!(delete(&db, id, "b"), Err(StatusCode::NOT_FOUND));
        for sub in ["b", "c", "d"] { flag(&db, id, sub).unwrap(); }
        assert!(read(&db, "j", None).unwrap().is_empty());
        delete(&db, id, "a").unwrap();
    }
}
