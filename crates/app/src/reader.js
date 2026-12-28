// Menyimpan halaman terakhir per bab (di perangkat) dan melompat ke sana saat dibuka lagi.
const episode = await dioxus.recv();
window.aniReadStop?.();

const key = "aninusa:baca:" + episode;
const store = (fn) => { try { return fn(window.localStorage); } catch { return null; } };
let stopped = false;
let pages = [];
const save = () => {
  if (!pages[0]?.isConnected) return;
  const i = pages.findIndex((p) => p.getBoundingClientRect().bottom > window.innerHeight / 2);
  store((s) => s.setItem(key, String(i < 0 ? pages.length - 1 : i)));
};
window.aniReadStop = () => {
  stopped = true;
  window.removeEventListener("scroll", save);
};

for (let n = 0; n < 60 && !document.querySelector("img.page"); n++) {
  await new Promise((r) => requestAnimationFrame(r));
}
pages = [...document.querySelectorAll("img.page")];
const saved = Math.min(Number(store((s) => s.getItem(key))) || 0, pages.length - 1);
if (saved > 0) {
  // Muat dulu halaman sebelumnya agar tingginya sudah pasti sebelum melompat.
  const before = pages.slice(0, saved + 1);
  before.forEach((p) => (p.loading = "eager"));
  await Promise.all(before.map((p) => p.decode().catch(() => {})));
  if (!stopped && window.scrollY < 50) pages[saved].scrollIntoView();
}
if (!stopped) window.addEventListener("scroll", save, { passive: true });
