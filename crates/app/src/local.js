// Putar file milik sendiri; tidak ada yang diunggah. Input file sengaja TIDAK dipasang di halaman:
// Dioxus mencegat klik input file di halaman, padahal dialog penggantinya tidak ada di Android.
const $ = (id) => document.getElementById(id);
// Rujukan disimpan agar input tidak dibuang sebelum dialog selesai.
let current;
const pick = (accept, multiple, use) => {
  const input = document.createElement("input");
  input.type = "file";
  input.accept = accept;
  input.multiple = multiple;
  input.onchange = () => input.files.length && use([...input.files]);
  current = input;
  input.click();
};
const dropSubs = (video) => video.querySelectorAll("track").forEach((t) => t.remove());
const actions = {
  "pilih-video": () => pick("video/*", false, ([file]) => {
    const video = $("lokal");
    URL.revokeObjectURL(video.src);
    dropSubs(video);
    video.src = URL.createObjectURL(file);
  }),
  "pilih-sub": () => pick("", false, async ([file]) => {
    let text = await file.text();
    if (!text.startsWith("WEBVTT")) {
      text = "WEBVTT\n\n" + text.replace(/\r/g, "").replace(/(\d\d:\d\d:\d\d),(\d{3})/g, "$1.$2");
    }
    const video = $("lokal");
    dropSubs(video);
    const track = document.createElement("track");
    track.kind = "subtitles";
    track.default = true;
    track.src = URL.createObjectURL(new Blob([text], { type: "text/vtt" }));
    video.append(track);
    track.track.mode = "showing";
  }),
  "pilih-gambar": () => pick("image/*", true, (files) => {
    const box = $("halaman");
    box.querySelectorAll("img").forEach((img) => URL.revokeObjectURL(img.src));
    // Urutan alami: halaman 2 sebelum halaman 10.
    files.sort((a, b) => a.name.localeCompare(b.name, undefined, { numeric: true }));
    box.replaceChildren(...files.map((file) => {
      const img = document.createElement("img");
      img.className = "page";
      img.alt = file.name;
      img.src = URL.createObjectURL(file);
      return img;
    }));
  }),
};
// Dipasang sekali untuk seluruh aplikasi, jadi tidak bergantung pada kapan layar digambar.
document.addEventListener("click", (event) => actions[event.target.id]?.());
