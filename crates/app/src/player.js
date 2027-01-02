// Dijalankan lewat document::eval. Menerima URL, mengirim true bila server gagal,
// atau false bila dihentikan karena ganti server / keluar halaman.
const [src, episode] = await dioxus.recv();
window.aniStop?.();

const video = document.getElementById("player");
if (!video) return dioxus.send(false);

// Posisi tonton terakhir per episode, disimpan di perangkat.
const key = "aninusa:posisi:" + episode;
const store = (fn) => { try { return fn(window.localStorage); } catch { return null; } };
let saved = Number(store((s) => s.getItem(key))) || 0;
let ready = false; // jangan menimpa posisi sebelum video siap
const save = () => {
  if (!ready || video.ended || video.currentTime < 5) return;
  saved = video.currentTime;
  store((s) => s.setItem(key, String(Math.floor(saved))));
};

let hls = null;
let done = false;
let finish;
const result = new Promise((resolve) => (finish = resolve));
const end = (failed) => {
  if (done) return;
  done = true;
  save();
  video.onerror = video.onloadedmetadata = video.ontimeupdate = video.onpause = video.onended = null;
  hls?.destroy();
  if (!failed) {
    video.removeAttribute("src");
    video.load();
  }
  finish(failed);
};
window.aniStop = () => end(false);

const Hls = /\.m3u8($|\?)/i.test(src) ? window.Hls : null;

if (!done) {
  video.onerror = () => end(true);
  video.onloadedmetadata = () => {
    // Hampir tamat: mulai dari awal.
    if (saved > 5 && !(saved > video.duration - 30)) video.currentTime = saved;
    ready = true;
  };
  video.ontimeupdate = () => Math.abs(video.currentTime - saved) >= 5 && save();
  video.onpause = save;
  video.onended = () => store((s) => s.removeItem(key));
  window.aniDash?.reset();
  window.aniDash = null;
  if (Hls?.isSupported()) {
    hls = new Hls();
    hls.on(Hls.Events.ERROR, (_, data) => data.fatal && end(true));
    hls.loadSource(src);
    hls.attachMedia(video);
  } else if (/\.mpd($|\?)/i.test(src) && window.dashjs) {
    window.aniDash = window.dashjs.MediaPlayer().create();
    window.aniDash.on("error", () => end(true));
    window.aniDash.initialize(video, src, true);
  } else {
    video.src = src; // MP4, atau HLS bawaan WebView
  }
  video.play()?.catch(() => {}); // autoplay boleh ditolak; tombol putar tetap ada
}

dioxus.send(await result);
