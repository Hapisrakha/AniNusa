// Kirim status notifikasi ("on", "off", "blocked", "" di luar Android) selama bagiannya tampil.
let last;
do {
  const now = window.AniNative?.state() ?? "";
  if (now !== last) dioxus.send((last = now));
  await new Promise((done) => setTimeout(done, 1500));
} while (document.getElementById("notif"));
