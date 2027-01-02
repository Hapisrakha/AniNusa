mod account;
mod auth;
mod catalog;
mod local;
mod comment;
mod moderation;
mod rating;
mod sync;

use axum::{http::StatusCode, routing::{get, post}, Router};
use std::{collections::HashMap, sync::{Arc, Mutex}};

pub struct Config { pub client_id: String, pub client_secret: String, pub public_url: String, pub app_link: String }

pub struct App {
    pub db: Mutex<rusqlite::Connection>,
    pub pending: Mutex<HashMap<String, auth::Pending>>,
    pub codes: Mutex<HashMap<String, auth::Grant>>,
    pub http: reqwest::Client,
    pub cfg: Config,
}
pub type Shared = Arc<App>;

pub fn internal<E: std::fmt::Display>(e: E) -> StatusCode {
    eprintln!("{e}");
    StatusCode::INTERNAL_SERVER_ERROR
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Perintah pengelola, dijalankan di folder berisi aninusa.db (tidak perlu env Google):
    // `cargo run -p aninusa-server -- laporan | blokir-akun EMAIL | buka-blokir EMAIL | hapus-akun EMAIL`
    let args: Vec<String> = std::env::args().skip(1).collect();
    if !args.is_empty() {
        let db = rusqlite::Connection::open("aninusa.db")?;
        db.execute_batch(include_str!("../schema.sql"))?;
        match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
            ["laporan"] => moderation::reported(&db)?.iter().chain(&moderation::reported_users(&db)?).for_each(|line| println!("{line}")),
            ["blokir-akun", email] => println!("Diblokir; {} komentar dihapus", moderation::ban(&db, email)?),
            ["buka-blokir", email] => println!("{} blokir dibuka", moderation::unban(&db, email)?),
            ["hapus-akun", email] => println!("{} akun dihapus", account::erase_email(&db, email)?),
            _ => return Err("perintah: laporan | blokir-akun EMAIL | buka-blokir EMAIL | hapus-akun EMAIL".into()),
        }
        return Ok(());
    }
    let env = |k: &str| std::env::var(k).map_err(|_| format!("env {k} belum diisi"));
    let cfg = Config {
        client_id: env("GOOGLE_CLIENT_ID")?,
        client_secret: env("GOOGLE_CLIENT_SECRET")?,
        public_url: env("PUBLIC_URL")?,
        app_link: env("APP_LINK")?,
    };
    let db = rusqlite::Connection::open("aninusa.db")?;
    db.execute_batch(include_str!("../schema.sql"))?;
    local::seed_admin(&db)?;
    let state = Arc::new(App {
        db: Mutex::new(db), pending: Default::default(), codes: Default::default(),
        http: reqwest::Client::new(), cfg,
    });
    let router = Router::new()
        .route("/auth/google/start", get(auth::start))
        .route("/auth/google/callback", get(auth::callback))
        .route("/auth/exchange", post(auth::exchange))
        .route("/auth/register", post(local::register))
        .route("/auth/login", post(local::login))
        .route("/me", get(auth::me).delete(account::remove))
        .route("/hapus-akun", get(account::page))
        .route("/privasi", get(account::privacy))
        .route("/syarat", get(account::terms))
        .route("/me/bookmarks", post(sync::bookmarks))
        .route("/me/history", post(sync::history))
        .route("/me/positions", post(sync::positions))
        .route("/auth/selesai", get(auth::done))
        .route("/catalog", get(catalog::list))
        .route("/genres", get(catalog::genres))
        .route("/catalog/{id}", get(catalog::detail))
        .route("/catalog/{id}/similar", get(catalog::similar))
        .route("/catalog/{id}/rating", get(rating::show).put(rating::save))
        .route("/catalog/{id}/comments", get(comment::list).post(comment::add))
        .route("/comments/{id}", axum::routing::delete(comment::remove))
        .route("/comments/{id}/report", post(comment::report))
        .route("/comments/{id}/block", post(comment::block_author))
        .route("/me/blocks", get(comment::has_blocks).delete(comment::unblock_all))
        .route("/comments/{id}/report-user", post(comment::report_author))
        .route("/episodes/{id}/mirrors", get(catalog::mirrors))
        .route("/episodes/{id}/pages", get(catalog::pages))
        .with_state(state);
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await?;
    axum::serve(listener, router).await?;
    Ok(())
}
