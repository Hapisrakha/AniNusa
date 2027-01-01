// Unduhan video untuk ditonton tanpa internet (hanya episode yang diizinkan server).
use dioxus::prelude::*;
use serde_json::{json, Value};

async fn run(cmd: &str, id: &str, arg: Value) -> Value {
    let mut eval = document::eval(include_str!("video.js"));
    if eval.send((cmd, id, arg)).is_err() { return Value::Null; }
    let out = eval.recv().await.unwrap_or_default();
    let _ = eval.send(true);
    out
}

#[component]
pub fn DownloadButton(ep: String, title: String) -> Element {
    let mut label = use_signal(|| "Unduh untuk tanpa internet");
    rsx! {
        button { onclick: move |_| {
                let (ep, title) = (ep.clone(), title.clone());
                label.set("Mengunduh…");
                spawn(async move {
                    let url = crate::get::<Vec<String>>(&format!("/episodes/{ep}/mirrors"), &[]).await.ok().and_then(|m| m.into_iter().next());
                    let ok = match url { Some(url) => run("save", &ep, json!({ "url": url, "title": title })).await == Value::Bool(true), None => false };
                    label.set(if ok { "Tersimpan (lihat di beranda)" } else { "Gagal, ketuk untuk coba lagi" });
                });
            },
            "{label}" }
    }
}

#[component]
pub fn Downloads() -> Element {
    let mut list = use_resource(|| run("list", "", Value::Null));
    let items = list.read().as_ref().and_then(|v| v.as_array().cloned()).unwrap_or_default();
    if items.is_empty() { return rsx! {}; }
    rsx! {
        h2 { "Video unduhan" }
        video { id: "offline", class: "yt", controls: true, "playsinline": "true" }
        for it in items {
            div { class: "servers", key: "{it[\"id\"]}",
                button { onclick: { let id = it["id"].as_str().unwrap_or("").to_string(); move |_| { let id = id.clone(); spawn(async move { run("play", &id, Value::Null).await; }); } },
                    {it["title"].as_str().unwrap_or("Video")} }
                button { onclick: { let id = it["id"].as_str().unwrap_or("").to_string(); move |_| { let id = id.clone(); spawn(async move { run("del", &id, Value::Null).await; list.restart(); }); } },
                    "Hapus" }
            }
        }
    }
}
