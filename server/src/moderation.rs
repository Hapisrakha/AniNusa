// Perintah moderasi untuk pengelola (lihat main.rs).
use rusqlite::Connection;

/// Blokir lewat email (tetap berlaku walau akun dihapus lalu dibuat lagi). Komentarnya ikut dihapus.
pub fn ban(db: &Connection, email: &str) -> rusqlite::Result<usize> {
    let email = email.to_lowercase();
    let tx = db.unchecked_transaction()?;
    tx.execute("INSERT OR IGNORE INTO banned VALUES(?1)", [&email])?;
    let removed = tx.execute("DELETE FROM comments WHERE sub IN (SELECT sub FROM users WHERE lower(email)=?1)", [&email])?;
    tx.execute("DELETE FROM user_reports WHERE reported IN (SELECT sub FROM users WHERE lower(email)=?1)", [&email])?;
    tx.commit()?;
    Ok(removed)
}

pub fn unban(db: &Connection, email: &str) -> rusqlite::Result<usize> {
    db.execute("DELETE FROM banned WHERE email=?1", [email.to_lowercase()])
}

/// Pengguna yang dilaporkan, dengan satu contoh komentarnya.
pub fn reported_users(db: &Connection) -> rusqlite::Result<Vec<String>> {
    let mut st = db.prepare(
        "SELECT u.email, count(*), max(r.body) FROM user_reports r JOIN users u ON u.sub=r.reported
         GROUP BY u.sub ORDER BY count(*) DESC")?;
    let rows = st.query_map([], |r| Ok(format!("pengguna | {} | {} pelapor | {:?}",
        r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, String>(2)?)))?;
    rows.collect()
}

/// Komentar yang punya laporan, terbanyak dulu.
pub fn reported(db: &Connection) -> rusqlite::Result<Vec<String>> {
    let mut st = db.prepare(
        "SELECT c.id, u.email, count(*), c.body FROM reports r
         JOIN comments c ON c.id=r.comment_id JOIN users u ON u.sub=c.sub
         GROUP BY c.id ORDER BY count(*) DESC, c.id DESC")?;
    // Isi komentar dicetak ter-escape agar tidak bisa mengacaukan terminal.
    let rows = st.query_map([], |r| Ok(format!("#{} | {} | {} laporan | {:?}",
        r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?, r.get::<_, String>(3)?)))?;
    rows.collect()
}
