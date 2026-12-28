// Serahkan daftar bookmark ke MainActivity.kt; di luar Android tidak berbuat apa-apa.
const api = await dioxus.recv();
const list = JSON.parse(localStorage.getItem("aninusa:bookmark") || "[]")
  .filter((x) => !x.deleted)
  .map((x) => ({ id: x.id, title: x.title }));
window.AniNative?.watch(api, JSON.stringify(list));
