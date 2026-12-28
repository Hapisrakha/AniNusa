// Ingat jumlah episode/bab yang sudah dilihat per judul.
const [id, count] = await dioxus.recv();
const key = "aninusa:jumlah:" + id;
if (count !== null) try { localStorage.setItem(key, count); } catch {}
dioxus.send(Number(localStorage.getItem(key) ?? -1));
await dioxus.recv();
