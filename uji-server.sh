#!/usr/bin/env bash
# Server uji untuk Codespaces/Linux: bash uji-server.sh
# Login Google tidak aktif kecuali variabel GOOGLE_* diisi sendiri.
set -e
cd "$(dirname "$0")"
export GOOGLE_CLIENT_ID="${GOOGLE_CLIENT_ID:-x}" GOOGLE_CLIENT_SECRET="${GOOGLE_CLIENT_SECRET:-x}"
if [ -n "$CODESPACE_NAME" ]; then
  PUBLIC_URL="${PUBLIC_URL:-https://$CODESPACE_NAME-8080.$GITHUB_CODESPACES_PORT_FORWARDING_DOMAIN}"
fi
export PUBLIC_URL="${PUBLIC_URL:-http://localhost:8080}"
export APP_LINK="${APP_LINK:-$PUBLIC_URL/auth/selesai}"

cargo build -p aninusa-server

# Isi data contoh (aman dijalankan berulang).
python3 - <<'PY'
import sqlite3
db = sqlite3.connect("aninusa.db")
for f in ("server/schema.sql", "server/seed.sql"):
    db.executescript(open(f, encoding="utf-8").read())
db.commit()
PY

if [ -n "$CODESPACE_NAME" ]; then
  echo
  echo "1) Tab Ports: ubah port 8080 menjadi Public."
  echo "2) Alamat server: https://$CODESPACE_NAME-8080.$GITHUB_CODESPACES_PORT_FORWARDING_DOMAIN"
  echo
fi
echo "Server berjalan di port 8080. Biarkan terminal ini terbuka."
exec cargo run -p aninusa-server
