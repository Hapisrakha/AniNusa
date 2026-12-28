// Bab manga tersimpan di IndexedDB. cmd: put, has, get, list, del.
const [cmd, id, value] = await dioxus.recv();
let out = null;
try {
  const req = (q) => new Promise((ok, no) => { q.onsuccess = () => ok(q.result); q.onerror = () => no(q.error); });
  const open = indexedDB.open("aninusa", 1);
  open.onupgradeneeded = () => { open.result.createObjectStore("bab"); open.result.createObjectStore("info"); };
  const db = await req(open);
  const write = cmd === "put" || cmd === "del";
  const tx = db.transaction(["bab", "info"], write ? "readwrite" : "readonly");
  const done = new Promise((ok, no) => { tx.oncomplete = ok; tx.onabort = () => no(tx.error); });
  const bab = tx.objectStore("bab"), info = tx.objectStore("info");
  if (cmd === "put") { bab.put(value.pages, id); info.put(value.info, id); out = true; }
  else if (cmd === "del") { bab.delete(id); info.delete(id); out = true; }
  else if (cmd === "has") out = (await req(info.count(id))) > 0;
  else if (cmd === "get") out = (await req(bab.get(id))) || null;
  else out = await req(info.getAll());
  await done;
  db.close();
} catch { out = null; }
dioxus.send(out);
await dioxus.recv();
