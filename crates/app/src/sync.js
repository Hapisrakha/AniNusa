// Kirim bookmark perangkat, lalu gabungkan balasan server ke penyimpanan.
// Bookmark milik akun lain di perangkat ini tidak boleh ikut terkirim.
const [owner, name] = await dioxus.recv();
const key = "aninusa:" + name;
try {
  const before = localStorage.getItem("aninusa:pemilik");
  if (before && before !== owner) ["bookmark", "riwayat"].forEach((n) => localStorage.removeItem("aninusa:" + n));
  localStorage.setItem("aninusa:pemilik", owner);
} catch {}
const read = () => { try { return JSON.parse(localStorage.getItem(key)) || []; } catch { return []; } };
dioxus.send(JSON.stringify(read()));
const reply = await dioxus.recv();
if (reply) {
  // Perubahan yang dibuat selagi menunggu tidak boleh tertimpa.
  const all = new Map(JSON.parse(reply).map((x) => [x.id, x]));
  for (const x of read()) if (!all.has(x.id) || (x.at || 0) > all.get(x.id).at) all.set(x.id, x);
  localStorage.setItem(key, JSON.stringify([...all.values()].sort((a, b) => (b.at || 0) - (a.at || 0))));
}
dioxus.send("");
await dioxus.recv();
