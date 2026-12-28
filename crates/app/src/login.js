// Kunci PKCE dan token sesi di perangkat. cmd: start, verifier, token, save, clear, pending, cancel.
const [cmd, value] = await dioxus.recv();
const V = "aninusa:verifier", A = "aninusa:verifier_at", T = "aninusa:sesi";
const b64 = (bytes) => btoa(String.fromCharCode(...new Uint8Array(bytes)))
  .replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
const challenge = async (v) => b64(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(v)));
let out = "";
try {
  if (cmd === "start") {
    const verifier = b64(crypto.getRandomValues(new Uint8Array(32)));
    out = await challenge(verifier);
    localStorage.setItem(V, verifier);
    localStorage.setItem(A, Date.now());
  } else if (cmd === "verifier") out = localStorage.getItem(V) || "";
  else if (cmd === "token") out = localStorage.getItem(T) || "";
  else if (cmd === "save") { localStorage.setItem(T, value); localStorage.removeItem(V); }
  else if (cmd === "clear") localStorage.removeItem(T);
  else if (cmd === "cancel") localStorage.removeItem(V);
  else if (cmd === "pending") { // Login yang belum selesai, paling lama 10 menit.
    const v = localStorage.getItem(V);
    if (v && Date.now() - localStorage.getItem(A) < 600000) out = await challenge(v);
  }
} catch {}
dioxus.send(out);
await dioxus.recv();
