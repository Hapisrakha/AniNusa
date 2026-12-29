use crate::{internal, Shared};
use axum::{extract::{Query, State}, http::{header::AUTHORIZATION, HeaderMap, StatusCode}, response::{Html, Redirect}, Json};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD as B64, Engine};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::time::{Duration, Instant};

const TTL: Duration = Duration::from_secs(300);

pub struct Pending { challenge: String, at: Instant }
pub struct Grant { challenge: String, sub: String, at: Instant }

fn random() -> String { B64.encode(rand::random::<[u8; 32]>()) }
pub(crate) fn hash(s: &str) -> String { B64.encode(Sha256::digest(s.as_bytes())) }

#[derive(Deserialize)] pub struct Start { challenge: String }
#[derive(Deserialize)] pub struct Callback { state: String, code: Option<String> }
#[derive(Deserialize)] struct Token { access_token: String }
#[derive(Deserialize)] struct User { sub: String, email: String }
#[derive(Deserialize)] pub struct Exchange { code: String, verifier: String }
#[derive(Serialize)] pub struct Session { session: String }

pub async fn start(State(app): State<Shared>, Query(q): Query<Start>) -> Result<Redirect, StatusCode> {
    if q.challenge.len() != 43 { return Err(StatusCode::BAD_REQUEST); }
    let state = random();
    {
        let mut p = app.pending.lock().unwrap();
        p.retain(|_, v| v.at.elapsed() < TTL);
        p.insert(state.clone(), Pending { challenge: q.challenge, at: Instant::now() });
    }
    let redirect = format!("{}/auth/google/callback", app.cfg.public_url);
    let url = reqwest::Url::parse_with_params("https://accounts.google.com/o/oauth2/v2/auth", [
        ("client_id", app.cfg.client_id.as_str()),
        ("redirect_uri", &redirect),
        ("response_type", "code"),
        ("scope", "openid email"),
        ("state", &state),
    ]).map_err(internal)?;
    Ok(Redirect::to(url.as_str()))
}

pub async fn callback(State(app): State<Shared>, Query(q): Query<Callback>) -> Result<Redirect, StatusCode> {
    let pending = app.pending.lock().unwrap().remove(&q.state);
    let pending = pending.filter(|p| p.at.elapsed() < TTL).ok_or(StatusCode::BAD_REQUEST)?;
    let code = q.code.ok_or(StatusCode::UNAUTHORIZED)?;
    let redirect = format!("{}/auth/google/callback", app.cfg.public_url);
    let token: Token = app.http.post("https://oauth2.googleapis.com/token")
        .form(&[
            ("client_id", app.cfg.client_id.as_str()),
            ("client_secret", &app.cfg.client_secret),
            ("code", &code),
            ("redirect_uri", &redirect),
            ("grant_type", "authorization_code"),
        ])
        .send().await.and_then(|r| r.error_for_status()).map_err(internal)?
        .json().await.map_err(internal)?;
    let user: User = app.http.get("https://openidconnect.googleapis.com/v1/userinfo")
        .bearer_auth(&token.access_token)
        .send().await.and_then(|r| r.error_for_status()).map_err(internal)?
        .json().await.map_err(internal)?;
    app.db.lock().unwrap().execute(
        "INSERT INTO users(sub,email) VALUES(?1,?2) ON CONFLICT(sub) DO UPDATE SET email=?2",
        [&user.sub, &user.email],
    ).map_err(internal)?;
    let once = random();
    let mut codes = app.codes.lock().unwrap();
    codes.retain(|_, v| v.at.elapsed() < TTL);
    codes.insert(once.clone(), Grant {
        challenge: pending.challenge, sub: user.sub, at: Instant::now(),
    });
    Ok(Redirect::to(&format!("{}?code={once}", app.cfg.app_link)))
}

pub async fn exchange(State(app): State<Shared>, Json(b): Json<Exchange>) -> Result<Json<Session>, StatusCode> {
    let grant = app.codes.lock().unwrap().remove(&b.code);
    let grant = grant
        .filter(|g| g.at.elapsed() < TTL && g.challenge == hash(&b.verifier))
        .ok_or(StatusCode::UNAUTHORIZED)?;
    let session = random();
    app.db.lock().unwrap().execute(
        "INSERT INTO sessions VALUES(?1, ?2, unixepoch() + 2592000)",
        [hash(&session), grant.sub],
    ).map_err(internal)?;
    Ok(Json(Session { session }))
}

// Pemilik sesi dari header "Authorization: Bearer".
pub fn user(db: &rusqlite::Connection, headers: &HeaderMap) -> Result<String, StatusCode> {
    let token = headers.get(AUTHORIZATION).and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer ")).ok_or(StatusCode::UNAUTHORIZED)?;
    db.query_row("SELECT sub FROM sessions WHERE token_hash=?1 AND expires_at>unixepoch()",
        [hash(token)], |r| r.get(0)).map_err(|_| StatusCode::UNAUTHORIZED)
}

pub async fn me(State(app): State<Shared>, headers: HeaderMap) -> Result<Json<String>, StatusCode> {
    let token = headers.get(AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or(StatusCode::UNAUTHORIZED)?;
    let email = app.db.lock().unwrap().query_row(
        "SELECT email FROM users JOIN sessions USING(sub) WHERE token_hash=?1 AND expires_at>unixepoch()",
        [hash(token)], |r| r.get(0),
    );
    email.map(Json).map_err(|_| StatusCode::UNAUTHORIZED)
}

#[derive(Deserialize)] pub struct Done { code: String }

// Menampilkan kode sekali pakai untuk disalin ke aplikasi. Kode divalidasi agar aman dimasukkan ke HTML.
pub async fn done(Query(q): Query<Done>) -> Result<Html<String>, StatusCode> {
    let safe = q.code.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    if q.code.len() != 43 || !safe { return Err(StatusCode::BAD_REQUEST); }
    Ok(Html(format!(
        "<!doctype html><meta charset=utf-8><meta name=viewport content='width=device-width'>\
         <h1>Kode AniNusa</h1><p style='font-size:20px;word-break:break-all;user-select:all'>{}</p>\
         <p>Salin kode ini ke aplikasi (berlaku 5 menit). Jangan kirim ke siapa pun.</p>",
        q.code
    )))
}
