use crate::{auth, internal, Shared};
use axum::{extract::State, http::{HeaderMap, StatusCode}, Json};
use rusqlite::OptionalExtension;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize, Clone)]
pub struct Mark { id: String, title: String, #[serde(default)] at: i64, #[serde(default)] deleted: bool }

// Per judul, perubahan terbaru menang; penghapusan disimpan sebagai penanda.
fn merge(old: Vec<Mark>, new: Vec<Mark>) -> Vec<Mark> {
    let mut all: HashMap<String, Mark> = HashMap::new();
    for m in old.into_iter().chain(new) {
        if all.get(&m.id).is_none_or(|x| x.at <= m.at) {
            all.insert(m.id.clone(), m);
        }
    }
    let mut list: Vec<Mark> = all.into_values().collect();
    list.sort_by(|a, b| b.at.cmp(&a.at).then_with(|| a.id.cmp(&b.id)));
    list.truncate(500);
    list
}

pub async fn bookmarks(State(app): State<Shared>, headers: HeaderMap, Json(client): Json<Vec<Mark>>)
    -> Result<Json<Vec<Mark>>, StatusCode> {
    save(&app, "bookmarks", &headers, client)
}

pub async fn positions(State(app): State<Shared>, headers: HeaderMap, Json(client): Json<Vec<Mark>>)
    -> Result<Json<Vec<Mark>>, StatusCode> {
    save(&app, "positions", &headers, client)
}

pub async fn history(State(app): State<Shared>, headers: HeaderMap, Json(client): Json<Vec<Mark>>)
    -> Result<Json<Vec<Mark>>, StatusCode> {
    save(&app, "history", &headers, client)
}

// `table` selalu nama tetap dari dua fungsi di atas, bukan masukan pengguna.
fn save(app: &Shared, table: &'static str, headers: &HeaderMap, client: Vec<Mark>)
    -> Result<Json<Vec<Mark>>, StatusCode> {
    if client.len() > 500 { return Err(StatusCode::PAYLOAD_TOO_LARGE); }
    let db = app.db.lock().unwrap();
    let sub = auth::user(&db, headers)?;
    let saved: Option<String> = db.query_row(&format!("SELECT data FROM {table} WHERE sub=?1"), [&sub], |r| r.get(0))
        .optional().map_err(internal)?;
    let old = match saved { Some(s) => serde_json::from_str(&s).map_err(internal)?, None => Vec::new() };
    let list = merge(old, client);
    db.execute(&format!("INSERT OR REPLACE INTO {table} VALUES(?1, ?2)"),
        [sub, serde_json::to_string(&list).map_err(internal)?]).map_err(internal)?;
    Ok(Json(list))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hapus_terbaru_menang_dan_data_lain_tetap() {
        let m = |id: &str, at, deleted| Mark { id: id.into(), title: id.into(), at, deleted };
        let out = merge(vec![m("a", 1, false), m("b", 5, false)], vec![m("a", 2, true), m("b", 4, true)]);
        assert!(!out[0].deleted && out[0].id == "b");
        assert!(out[1].deleted && out[1].id == "a");
    }
}
