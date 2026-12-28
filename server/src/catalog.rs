use crate::{internal, Shared};
use aninusa_core::{Anime, Detail, Episode};
use axum::{extract::{Path, Query, State}, http::StatusCode, Json};
use rusqlite::OptionalExtension;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Search { #[serde(default)] q: String, #[serde(default)] page: u32, #[serde(default)] kind: String, #[serde(default)] genre: String }

fn anime(r: &rusqlite::Row) -> rusqlite::Result<Anime> {
    Ok(Anime { id: r.get(0)?, title: r.get(1)?, synopsis: r.get(2)?, kind: r.get(3)? })
}

pub async fn list(State(app): State<Shared>, Query(s): Query<Search>) -> Result<Json<Vec<Anime>>, StatusCode> {
    let db = app.db.lock().unwrap();
    let mut st = db.prepare("SELECT id,title,synopsis,kind FROM anime
        WHERE (?1='' OR instr(lower(title), lower(?1))>0) AND (?3='' OR kind=?3)
        AND (?4='' OR id IN (SELECT anime_id FROM genres WHERE genre=?4)) ORDER BY title LIMIT 20 OFFSET ?2").map_err(internal)?;
    let rows = st.query_map(rusqlite::params![s.q, i64::from(s.page) * 20, s.kind, s.genre], anime)
        .and_then(|r| r.collect::<Result<Vec<_>, _>>()).map_err(internal)?;
    Ok(Json(rows))
}

pub async fn genres(State(app): State<Shared>) -> Result<Json<Vec<String>>, StatusCode> {
    let db = app.db.lock().unwrap();
    let mut st = db.prepare("SELECT DISTINCT genre FROM genres ORDER BY genre").map_err(internal)?;
    let rows = st.query_map([], |r| r.get(0))
        .and_then(|r| r.collect::<Result<Vec<String>, _>>()).map_err(internal)?;
    Ok(Json(rows))
}

pub async fn detail(State(app): State<Shared>, Path(id): Path<String>) -> Result<Json<Detail>, StatusCode> {
    let db = app.db.lock().unwrap();
    let found = db.query_row("SELECT id,title,synopsis,kind FROM anime WHERE id=?1", [&id], anime)
        .optional().map_err(internal)?.ok_or(StatusCode::NOT_FOUND)?;
    let mut st = db.prepare("SELECT id,number,downloadable FROM episodes WHERE anime_id=?1 ORDER BY number")
        .map_err(internal)?;
    let episodes = st.query_map([&id], |r| Ok(Episode { id: r.get(0)?, number: r.get(1)?, downloadable: r.get(2)? }))
        .and_then(|r| r.collect::<Result<Vec<_>, _>>()).map_err(internal)?;
    Ok(Json(Detail { anime: found, episodes }))
}

fn urls(app: &Shared, sql: &str, id: &str) -> Result<Json<Vec<String>>, StatusCode> {
    let db = app.db.lock().unwrap();
    let mut st = db.prepare(sql).map_err(internal)?;
    let urls = st.query_map([id], |r| r.get(0))
        .and_then(|r| r.collect::<Result<Vec<String>, _>>()).map_err(internal)?;
    if urls.is_empty() { return Err(StatusCode::NOT_FOUND); }
    Ok(Json(urls))
}

pub async fn mirrors(State(app): State<Shared>, Path(id): Path<String>) -> Result<Json<Vec<String>>, StatusCode> {
    urls(&app, "SELECT url FROM mirrors WHERE episode_id=?1 ORDER BY priority", &id)
}

pub async fn pages(State(app): State<Shared>, Path(id): Path<String>) -> Result<Json<Vec<String>>, StatusCode> {
    urls(&app, "SELECT url FROM pages WHERE episode_id=?1 ORDER BY number", &id)
}

// Rekomendasi sederhana: judul dengan genre sama, yang paling banyak cocok di atas.
pub async fn similar(State(app): State<Shared>, Path(id): Path<String>) -> Result<Json<Vec<Anime>>, StatusCode> {
    let db = app.db.lock().unwrap();
    let mut st = db.prepare("SELECT a.id,a.title,a.synopsis,a.kind FROM genres g1
        JOIN genres g2 ON g2.genre=g1.genre AND g2.anime_id<>g1.anime_id
        JOIN anime a ON a.id=g2.anime_id
        WHERE g1.anime_id=?1 GROUP BY a.id ORDER BY count(*) DESC, a.title LIMIT 6").map_err(internal)?;
    let rows = st.query_map([&id], anime)
        .and_then(|r| r.collect::<Result<Vec<_>, _>>()).map_err(internal)?;
    Ok(Json(rows))
}
