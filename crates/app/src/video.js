// Video unduhan di IndexedDB. cmd: list, save, del, play.
const [cmd, id, arg] = await dioxus.recv();
let out = null;
try {
  const req = (q) => new Promise((ok, no) => { q.onsuccess = () => ok(q.result); q.onerror = () => no(q.error); });
  const open = indexedDB.open("aninusa-video", 1);
  open.onupgradeneeded = () => { open.result.createObjectStore("data"); open.result.createObjectStore("info"); };
  const db = await req(open);
  const st = (n, m) => db.transaction(n, m).objectStore(n);
  const get = async (u) => { const r = await fetch(u); if (!r.ok) throw new Error(r.status); return r; };
  if (cmd === "list") out = await req(st("info").getAll());
  else if (cmd === "del") { await req(st("data", "readwrite").delete(id)); await req(st("info", "readwrite").delete(id)); out = true; }
  else if (cmd === "save") {
    let url = arg.url, data;
    if (/\.m3u8($|\?)/i.test(url)) {
      let text = await (await get(url)).text();
      if (text.includes("#EXT-X-STREAM-INF")) {
        // Playlist induk: ambil kualitas terendah.
        const l = text.split("\n").map((x) => x.trim());
        const v = l.map((x, i) => x.startsWith("#EXT-X-STREAM-INF") ? [Number((x.match(/[:,]BANDWIDTH=(\d+)/) || [])[1] || 0), l[i + 1]] : null)
          .filter(Boolean).sort((a, b) => a[0] - b[0])[0];
        url = new URL(v[1], url).href;
        text = await (await get(url)).text();
      }
      if (/#EXT-X-(KEY:METHOD=(?!NONE)|MAP|BYTERANGE)/.test(text)) throw new Error("format");
      const parts = [], lines = [];
      for (const x of text.split("\n").map((y) => y.trim()).filter(Boolean)) {
        if (x.startsWith("#")) lines.push(x);
        else { lines.push(parts.length); parts.push(await (await get(new URL(x, url).href)).blob()); }
      }
      data = { lines, parts };
    } else data = { file: await (await get(url)).blob() };
    await req(st("data", "readwrite").put(data, id));
    await req(st("info", "readwrite").put({ id, title: arg.title }, id));
    out = true;
  } else if (cmd === "play") {
    const d = await req(st("data").get(id));
    const video = document.getElementById("offline");
    window.aniOffline?.destroy();
    window.aniOffline = null;
    if (d.file) video.src = URL.createObjectURL(d.file);
    else {
      const urls = d.parts.map((p) => URL.createObjectURL(p));
      const list = d.lines.map((x) => (typeof x === "number" ? urls[x] : x)).join("\n");
      const src = URL.createObjectURL(new Blob([list], { type: "application/vnd.apple.mpegurl" }));
      if (window.Hls?.isSupported()) {
        window.aniOffline = new window.Hls();
        window.aniOffline.loadSource(src);
        window.aniOffline.attachMedia(video);
      } else video.src = src;
    }
    video.play().catch(() => {});
    out = true;
  }
} catch { out = null; }
dioxus.send(out);
await dioxus.recv();
