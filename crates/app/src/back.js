// Tombol Kembali HP: WryActivity hanya memanggil webView.goBack() bila WebView punya riwayat.
// Selama bukan di Home, pasang satu entri penjaga; saat entri itu dilepas, beri tahu Rust.
let guarded = false;
let ignore = false;
window.addEventListener("popstate", () => {
  if (ignore) { ignore = false; return; }
  const full = document.querySelector("#stage.full");
  if (full) { // Kembali pertama hanya menutup layar penuh.
    full.classList.remove("full");
    history.pushState(null, "");
    return;
  }
  guarded = false;
  dioxus.send(true);
});
for (;;) {
  const deeper = await dioxus.recv();
  if (deeper && !guarded) {
    guarded = true;
    history.pushState(null, "");
  } else if (!deeper && guarded) {
    guarded = false;
    ignore = true;
    history.back();
  }
}
