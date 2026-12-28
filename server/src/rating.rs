use crate::{auth, internal, Shared};
use axum::{extract::{Path, State}, http::{HeaderMap, StatusCode}, Json};
use rusqlite::{Connection, OptionalExtension};
use serde::Serialize;

#[derive(Serialize)]
pub struct Rating { average: f64, count: u32, mine: Option<u8> }

fn read(db: &Connection, id: &str, sub: Option<&str>) -> rusqlite::Result<Rating> {
    let (average, count) = db.query_row(
        "SELECT coalesce(avg(score), 0.0), count(*) FROM ratings WHERE anime_id=?1",
        [id], |r| Ok((r.get(0)?, r.get(1)?)))?;
    let mine = match sub {
        Some(sub) => db.query_row("SELECT score FROM ratings WHERE anime_id=?1 AND sub=?2",
            [id, sub], |r| r.get(0)).optional()?,
        None => None,
    };
    Ok(Rating { average, count, mine })
}

// Satu nilai per akun per judul; memilih lagi mengganti nilai lama.
fn store(db: &Connection, id: &str, sub: &str, score: u8) -> rusqlite::Result<Rating> {
    db.execute("INSERT OR REPLACE INTO ratings VALUES(?1, ?2, ?3)", rusqlite::params![sub, id, score])?;
    read(db, id, Some(sub))
}

pub async fn show(State(app): State<Shared>, Path(id): Path<String>, headers: HeaderMap)
    -> Result<Json<Rating>, StatusCode> {
    let db = app.db.lock().unwrap();
    let sub = auth::user(&db, &headers).ok();
    read(&db, &id, sub.as_deref()).map(Json).map_err(internal)
}

pub async fn save(State(app): State<Shared>, Path(id): Path<String>, headers: HeaderMap, Json(score): Json<u8>)
    -> Result<Json<Rating>, StatusCode> {
    if !(1..=5).contains(&score) { return Err(StatusCode::BAD_REQUEST); }
    let db = app.db.lock().unwrap();
    let sub = auth::user(&db, &headers)?;
    db.query_row("SELECT 1 FROM anime WHERE id=?1", [&id], |_| Ok(()))
        .optional().map_err(internal)?.ok_or(StatusCode::NOT_FOUND)?;
    store(&db, &id, &sub, score).map(Json).map_err(internal)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn satu_nilai_per_akun() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(include_str!("../schema.sql")).unwrap();
        db.execute_batch("INSERT INTO users VALUES('a','a@x'),('b','b@x');
            INSERT INTO anime VALUES('j','J','','anime','uji');").unwrap();
        store(&db, "j", "a", 1).unwrap();
        store(&db, "j", "a", 5).unwrap();
        let r = store(&db, "j", "b", 4).unwrap();
        assert_eq!((r.average, r.count, r.mine), (4.5, 2, Some(4)));
    }
}
