pub mod logika;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Anime { pub id: String, pub title: String, pub synopsis: String, pub kind: String }

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Episode { pub id: String, pub number: u32, pub downloadable: bool }

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Detail { pub anime: Anime, pub episodes: Vec<Episode> }
