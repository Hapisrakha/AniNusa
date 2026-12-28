// Daftar bookmark dan riwayat di perangkat. mode: "get", "add", atau "toggle".
const [name, item, mode] = await dioxus.recv();
const key = "aninusa:" + name;
let list = [];
try { list = JSON.parse(window.localStorage.getItem(key)) || []; } catch {}
if (item && name === "bookmark") {
  // Hapus disimpan sebagai penanda supaya ikut tersinkron.
  const old = list.find((x) => x.id === item.id);
  list = list.filter((x) => x.id !== item.id);
  list.unshift({ ...item, at: Date.now(), deleted: !!old && !old.deleted });
  try { window.localStorage.setItem(key, JSON.stringify(list.slice(0, 500))); } catch {}
} else if (item) {
  const had = list.some((x) => x.id === item.id);
  list = list.filter((x) => x.id !== item.id);
  if (mode === "add" || !had) list.unshift(name === "riwayat" ? { ...item, at: Date.now() } : item);
  list = list.slice(0, name.startsWith("eps:") ? 2000 : 50);
  try { window.localStorage.setItem(key, JSON.stringify(list)); } catch {}
}
dioxus.send(list.filter((x) => !x.deleted));
await dioxus.recv();
