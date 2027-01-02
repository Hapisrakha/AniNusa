// Sinkron posisi tonton/baca; waktu perubahan dicatat di "aninusa:sinkron".
const meta = "aninusa:sinkron";
const isPos = (k) => /^aninusa:(posisi|baca):/.test(k);
const [owner] = await dioxus.recv();
let seen = {};
try { seen = JSON.parse(localStorage.getItem(meta)) || {}; } catch {}
if (seen.owner && seen.owner !== owner) { Object.keys(localStorage).filter(isPos).forEach((k) => localStorage.removeItem(k)); seen = {}; }
const map = seen.map || {};
for (const k of Object.keys(localStorage).filter(isPos)) { const v = localStorage.getItem(k); if (!map[k] || map[k][0] !== v) map[k] = [v, Date.now()]; }
// Posisi yang dihapus (tamat) disinkronkan sebagai 0.
for (const k in map) if (localStorage.getItem(k) === null && map[k][0] !== "0") map[k] = ["0", Date.now()];
dioxus.send(JSON.stringify(Object.entries(map).map(([id, [title, at]]) => ({ id, title, at, deleted: false })).sort((a, b) => b.at - a.at).slice(0, 500)));
const reply = await dioxus.recv();
if (reply) for (const x of JSON.parse(reply)) {
  // Perubahan yang dibuat selagi menunggu tidak ditimpa.
  if (!isPos(x.id) || (map[x.id] && localStorage.getItem(x.id) !== null && localStorage.getItem(x.id) !== map[x.id][0])) continue;
  localStorage.setItem(x.id, x.title);
  map[x.id] = [x.title, x.at];
}
localStorage.setItem(meta, JSON.stringify({ owner, map }));
dioxus.send("");
await dioxus.recv();
