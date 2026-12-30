// Akun sendiri: email + kata sandi (Argon2). Menggantikan login Google.
use crate::{auth, internal, Shared};
use argon2::{password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString}, Argon2};
use axum::{extract::State, http::StatusCode, Json};
use serde::Deserialize;
use std::{collections::HashMap, sync::{LazyLock, Mutex}, time::Instant};

#[derive(Deserialize)] pub struct Cred { email: String, password: String }
// Batas coba-coba: 5 kali gagal per email per 10 menit.
static FAILS: LazyLock<Mutex<HashMap<String, (u32, Instant)>>> = LazyLock::new(Default::default);

fn random() -> String { SaltString::generate(&mut OsRng).to_string() }
fn hash_password(p: &str) -> Option<String> {
    Argon2::default().hash_password(p.as_bytes(), &SaltString::generate(&mut OsRng)).ok().map(|h| h.to_string())
}
fn session(db: &rusqlite::Connection, sub: &str) -> Result<Json<String>, StatusCode> {
    let token = random() + &random();
    db.execute("INSERT INTO sessions VALUES(?1, ?2, unixepoch() + 2592000)", [auth::hash(&token), sub.into()]).map_err(internal)?;
    Ok(Json(token))
}
fn create(db: &rusqlite::Connection, sub: &str, email: &str, hash: &str) -> rusqlite::Result<()> {
    db.execute("INSERT OR IGNORE INTO users VALUES(?1, ?2)", [sub, email])?;
    db.execute("INSERT OR REPLACE INTO passwords VALUES(?1, ?2)", [sub, hash]).map(|_| ())
}
fn admin_email() -> Option<String> { std::env::var("ADMIN_EMAIL").ok().map(|e| e.trim().to_lowercase()) }

// Akun admin hanya dibuat dari env, supaya orang lain tidak bisa mendaftarkan email admin.
pub fn seed_admin(db: &rusqlite::Connection) -> rusqlite::Result<()> {
    if let (Some(email), Ok(pass)) = (admin_email(), std::env::var("ADMIN_PASSWORD")) {
        if let (true, Some(hash)) = (pass.len() >= 8, hash_password(&pass)) { create(db, "local:admin", &email, &hash)?; }
    }
    Ok(())
}

pub async fn register(State(app): State<Shared>, Json(c): Json<Cred>) -> Result<Json<String>, StatusCode> {
    let email = c.email.trim().to_lowercase();
    if !email.contains('@') || email.len() > 100 || !(8..=100).contains(&c.password.len()) { return Err(StatusCode::BAD_REQUEST); }
    if admin_email().as_deref() == Some(email.as_str()) { return Err(StatusCode::FORBIDDEN); }
    let hash = hash_password(&c.password).ok_or(StatusCode::INTERNAL_SERVER_ERROR)?;
    let db = app.db.lock().unwrap();
    let used: bool = db.query_row("SELECT EXISTS(SELECT 1 FROM users WHERE email=?1)", [&email], |r| r.get(0)).map_err(internal)?;
    if used { return Err(StatusCode::CONFLICT); }
    let sub = format!("local:{}", random());
    create(&db, &sub, &email, &hash).map_err(internal)?;
    session(&db, &sub)
}

pub async fn login(State(app): State<Shared>, Json(c): Json<Cred>) -> Result<Json<String>, StatusCode> {
    let email = c.email.trim().to_lowercase();
    {
        let mut fails = FAILS.lock().unwrap();
        fails.retain(|_, (_, at)| at.elapsed().as_secs() < 600);
        // Dihitung sebelum diperiksa, supaya permintaan serentak tidak lolos.
        let e = fails.entry(email.clone()).or_insert((0, Instant::now()));
        e.0 += 1;
        if e.0 > 5 { return Err(StatusCode::TOO_MANY_REQUESTS); }
    }
    let found: Option<(String, String)> = app.db.lock().unwrap().query_row(
        "SELECT u.sub, p.hash FROM users u JOIN passwords p ON p.sub=u.sub WHERE u.email=?1",
        [&email], |r| Ok((r.get(0)?, r.get(1)?))).ok();
    let (sub, hash) = found.ok_or(StatusCode::UNAUTHORIZED)?;
    PasswordHash::new(&hash).ok().and_then(|h| Argon2::default().verify_password(c.password.as_bytes(), &h).ok())
        .ok_or(StatusCode::UNAUTHORIZED)?;
    FAILS.lock().unwrap().remove(&email);
    session(&app.db.lock().unwrap(), &sub)
}
