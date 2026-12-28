use aninusa_core::{logika::next_server, Anime, Detail, Episode};
use dioxus::prelude::*;
use serde::de::DeserializeOwned;

// Emulator Android memakai 10.0.2.2 untuk menjangkau komputer.
// HP asli: ANINUSA_API=http://IP-KOMPUTER:8080 saat build.
mod discover;

const API: &str = match option_env!("ANINUSA_API") {
    Some(v) => v,
    None => "http://10.0.2.2:8080",
};

// ANINUSA_API=demo: data contoh ikut di APK, jadi bisa diuji tanpa server.
fn demo<T: DeserializeOwned>(path: &str, query: &[(&str, &str)]) -> Result<T, String> {
    let json = match path {
        "/catalog" => include_str!("../demo/catalog.json"),
        "/genres" => include_str!("../demo/genres.json"),
        "/catalog/demo" => include_str!("../demo/anime.json"),
        "/catalog/demo-m" => include_str!("../demo/manga.json"),
        "/catalog/demo/similar" => include_str!("../demo/similar.json"),
        "/catalog/demo-m/similar" => include_str!("../demo/similar-m.json"),
        "/episodes/demo-1/mirrors" => include_str!("../demo/mirrors.json"),
        "/episodes/demo-m-1/pages" => include_str!("../demo/pages.json"),
        "/episodes/demo-2/mirrors" => include_str!("../demo/mirrors2.json"),
        "/episodes/demo-m-2/pages" => include_str!("../demo/pages2.json"),
        _ => return Err("Tidak ada di data demo".to_string()),
    };
    let mut value: serde_json::Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    // Tiru pencarian server: cocokkan judul tanpa membedakan huruf besar/kecil.
    if path == "/catalog" {
        let q = query.iter().find(|(k, _)| *k == "q").map_or("", |(_, v)| *v).to_lowercase();
        let kind = query.iter().find(|(k, _)| *k == "kind").map_or("", |(_, v)| *v);
        let genre = query.iter().find(|(k, _)| *k == "genre").map_or("", |(_, v)| *v);
        if let Some(list) = value.as_array_mut() {
            list.retain(|a| kind.is_empty() || a["kind"] == kind);
            list.retain(|a| {
                genre.is_empty()
                    || a["genres"].as_array().is_some_and(|g| g.iter().any(|x| x.as_str() == Some(genre)))
            });
            list.retain(|a| a["title"].as_str().unwrap_or("").to_lowercase().contains(&q));
        }
    }
    serde_json::from_value(value).map_err(|e| e.to_string())
}

async fn get<T: DeserializeOwned>(path: &str, query: &[(&str, &str)]) -> Result<T, String> {
    if API == "demo" {
        return demo(path, query);
    }
    let res = reqwest::Client::new()
        .get(format!("{API}{path}"))
        .query(query)
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(|e| e.to_string())?;
    res.json().await.map_err(|e| e.to_string())
}

#[derive(serde::Serialize, serde::Deserialize, Clone)]
struct Saved { id: String, title: String }

async fn library(name: impl serde::Serialize, item: Option<Saved>, mode: &'static str) -> Vec<Saved> {
    let mut eval = document::eval(include_str!("library.js"));
    if eval.send((name, item, mode)).is_err() {
        return Vec::new();
    }
    let list = eval.recv().await;
    // Skrip baru selesai setelah hasilnya diterima (cegah EvalError::Finished).
    let _ = eval.send(true);
    list.unwrap_or_default()
}

fn route_to(anime: &str, e: &Episode, reader: bool) -> Route {
    let (anime, ep, number) = (anime.to_string(), e.id.clone(), e.number);
    if reader {
        Route::Reader { anime, ep, number }
    } else {
        Route::Player { anime, ep, number }
    }
}

// Catat episode/bab yang dibuka; yang terakhir ada di urutan pertama.
fn use_opened(anime: &str, ep: &str) {
    use_hook(|| {
        let name = format!("eps:{anime}");
        let item = Saved { id: ep.to_string(), title: String::new() };
        spawn(async move {
            library(name, Some(item), "add").await;
        });
    });
}

// Jumlah episode/bab yang terakhir dilihat; -1 bila belum pernah. `set` menyimpan jumlah baru.
async fn seen(id: &str, set: Option<usize>) -> i64 {
    let mut eval = document::eval(include_str!("seen.js"));
    if eval.send((id, set)).is_err() {
        return -1;
    }
    let old = eval.recv::<i64>().await.unwrap_or(-1);
    let _ = eval.send(true);
    old
}

#[component]
fn NewBadge(id: String) -> Element {
    let res = use_resource(move || {
        let id = id.clone();
        async move {
            let total = get::<Detail>(&format!("/catalog/{id}"), &[]).await.ok()?.episodes.len() as i64;
            let old = seen(&id, None).await;
            (old >= 0 && total > old).then_some(total - old)
        }
    });
    let fresh = *res.read();
    match fresh {
        Some(Some(n)) => rsx! { small { "{n} baru" } },
        _ => rsx! {},
    }
}

#[component]
fn Shelf(title: &'static str, name: &'static str, max: usize) -> Element {
    let res = use_resource(move || library(name, None, "get"));
    let items = res.read().as_ref().cloned().unwrap_or_default();
    rsx! {
        if !items.is_empty() {
            h2 { "{title}" }
            for s in items.into_iter().take(max) {
                Link { key: "{s.id}", class: "row", to: Route::AnimePage { id: s.id.clone() },
                    strong { "{s.title}" }
                    if name == "bookmark" {
                        NewBadge { id: s.id.clone() }
                    }
                }
            }
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq)]
struct Offline { id: String, anime: String, title: String, number: u32 }

async fn offline<T: DeserializeOwned>(cmd: &str, id: &str, value: impl serde::Serialize) -> Option<T> {
    let mut eval = document::eval(include_str!("offline.js"));
    eval.send((cmd, id, value)).ok()?;
    let out = eval.recv::<Option<T>>().await.ok().flatten();
    let _ = eval.send(true);
    out
}

// Gambar diambil lewat Rust (tidak terhalang CORS) lalu disimpan sebagai data URI.
async fn download(ep: &str) -> Result<Vec<String>, String> {
    use base64::Engine;
    let urls: Vec<String> = get(&format!("/episodes/{ep}/pages"), &[]).await?;
    let mut pages = Vec::new();
    for url in urls {
        if url.starts_with("data:") {
            pages.push(url);
            continue;
        }
        let res = reqwest::get(&url).await.and_then(|r| r.error_for_status()).map_err(|e| e.to_string())?;
        let kind = res.headers().get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok()).unwrap_or("image/jpeg").to_string();
        let bytes = res.bytes().await.map_err(|e| e.to_string())?;
        let data = base64::engine::general_purpose::STANDARD.encode(bytes);
        pages.push(format!("data:{kind};base64,{data}"));
    }
    Ok(pages)
}

#[component]
fn Download(item: Offline) -> Element {
    let mut state = use_signal(|| "Unduh bab ini");
    let id = item.id.clone();
    use_future(move || {
        let id = id.clone();
        async move {
            if offline::<bool>("has", &id, ()).await == Some(true) {
                state.set("Hapus unduhan");
            }
        }
    });
    rsx! {
        button { class: "dl", disabled: state() == "Mengunduh…",
            onclick: move |_| {
                let item = item.clone();
                spawn(async move {
                    if state() == "Hapus unduhan" {
                        offline::<bool>("del", &item.id, ()).await;
                        state.set("Unduh bab ini");
                        return;
                    }
                    state.set("Mengunduh…");
                    let ok = match download(&item.id).await {
                        Ok(pages) => {
                            let value = serde_json::json!({ "pages": pages, "info": item });
                            offline::<bool>("put", &item.id, value).await == Some(true)
                        }
                        Err(_) => false,
                    };
                    state.set(if ok { "Hapus unduhan" } else { "Gagal, coba lagi" });
                });
            },
            "{state}"
        }
    }
}

// Daftar di Home menuju pembaca langsung, jadi bisa dibuka tanpa internet.
#[component]
fn Downloads() -> Element {
    let res = use_resource(|| offline::<Vec<Offline>>("list", "", ()));
    let items = res.read().as_ref().cloned().flatten().unwrap_or_default();
    rsx! {
        if !items.is_empty() {
            h2 { "Unduhan" }
            for d in items {
                Link { key: "{d.id}", class: "row",
                    to: Route::Reader { anime: d.anime.clone(), ep: d.id.clone(), number: d.number },
                    strong { "{d.title}" }
                    small { "Bab {d.number}" }
                }
            }
        }
    }
}

#[derive(Routable, Clone, PartialEq)]
enum Route {
    #[layout(Shell)]
    #[route("/")]
    Home {},
    #[route("/lokal")]
    Local {},
    #[route("/anime/:id")]
    AnimePage { id: String },
    #[route("/play/:anime/:ep/:number")]
    Player { anime: String, ep: String, number: u32 },
    #[route("/read/:anime/:ep/:number")]
    Reader { anime: String, ep: String, number: u32 },
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    // hls.js 1.5.17 ikut dibundel (lihat vendor/LICENSE), jadi tidak bergantung pada CDN.
    use_hook(|| {
        document::eval(include_str!("../vendor/hls.min.js"));
        document::eval(include_str!("local.js"));
        document::eval("if (localStorage.getItem('aninusa:tema') === 'terang') document.documentElement.classList.add('terang')");
    });
    rsx! {
        style { {include_str!("fonts.css")} }
        style { {include_str!("main.css")} }
        Router::<Route> {}
    }
}

// Bungkus semua layar agar tombol Kembali HP mengikuti router (lihat back.js).
#[component]
fn Shell() -> Element {
    let route = use_route::<Route>();
    let nav = use_navigator();
    let eval = use_hook(|| document::eval(include_str!("back.js")));
    use_future(move || async move {
        let mut eval = eval;
        while eval.recv::<bool>().await.is_ok() {
            nav.go_back();
        }
    });
    use_effect(use_reactive!(|route| {
        let _ = eval.send(route != Route::Home {});
    }));
    rsx! { Outlet::<Route> {} }
}

// Pemilihan dan pemutaran file ada di local.js.
#[component]
fn Local() -> Element {
    rsx! {
        main {
            Back {}
            h1 { "File dari HP" }
            div { class: "servers",
                button { id: "pilih-video", "Pilih video" }
                button { id: "pilih-sub", "Pilih subtitle" }
                button { id: "pilih-gambar", "Pilih halaman manga" }
            }
            div { id: "stage",
                video { id: "lokal", controls: true, "playsinline": "true", "controlslist": "nofullscreen" }
                button {
                    onclick: move |_| {
                        document::eval("document.getElementById('stage').classList.toggle('full')");
                    },
                }
            }
            Controls {}
            small { "File tetap di HP, tidak diunggah. Video MP4 atau WebM, subtitle .srt atau .vtt." }
            div { id: "halaman" }
        }
    }
}

#[component]
fn Back() -> Element {
    rsx! { button { onclick: move |_| navigator().go_back(), "Kembali" } }
}

#[component]
fn Failure(message: String, retry: EventHandler<()>) -> Element {
    rsx! {
        p { "Gagal memuat data. Periksa koneksi lalu coba lagi." }
        details { summary { "Detail teknis" } small { "{message}" } }
        button { onclick: move |_| retry.call(()), "Coba lagi" }
    }
}

#[component]
fn Home() -> Element {
    let mut q = use_signal(String::new);
    let mut synced = use_signal(|| 0u32);
    let mut kind = use_signal(|| "");
    let mut genre = use_signal(String::new);
    let genres = use_resource(|| async { get::<Vec<String>>("/genres", &[]).await.unwrap_or_default() });
    // Daftar yang diperiksa di latar belakang mengikuti bookmark.
    use_effect(move || {
        let _ = synced();
        let eval = document::eval(include_str!("notify.js"));
        let _ = eval.send(API);
    });
    let mut list = use_resource(move || async move {
        let (text, k, g) = (q(), kind(), genre());
        get::<Vec<Anime>>("/catalog", &[("q", text.as_str()), ("kind", k), ("genre", g.as_str())]).await
    });
    let body = match &*list.read() {
        None => rsx! { p { class: "load", "Sebentar, sedang disiapkan…" } },
        Some(Err(e)) => rsx! { Failure { message: e.clone(), retry: move |_| list.restart() } },
        Some(Ok(items)) if items.is_empty() => rsx! { p { "Tidak ada judul. Coba kata atau kategori lain." } },
        Some(Ok(items)) => rsx! {
            for a in items.iter() {
                Link { key: "{a.id}", class: "row", to: Route::AnimePage { id: a.id.clone() },
                    strong { "{a.title}" }
                    small { "{a.kind}" }
                }
            }
        },
    };
    let tags = genres.read().as_ref().cloned().unwrap_or_default();
    rsx! {
        main {
            div { class: "brand",
                svg { width: "44", height: "44", view_box: "0 0 100 100",
                    rect { width: "100", height: "100", rx: "24", fill: "#FFB020" }
                    path { d: "M50 30C38 22 26 22 18 26V74C28 70 40 71 50 78C60 71 72 70 82 74V26C74 22 62 22 50 30Z", fill: "#14121F" }
                    path { d: "M42 40L64 52L42 64Z", fill: "#FFB020" }
                }
                h1 { "AniNusa" }
            }
            p { class: "sapa", "Mau nonton atau baca apa hari ini?" }
            button { class: "tema",
                onclick: move |_| { document::eval("localStorage.setItem('aninusa:tema', document.documentElement.classList.toggle('terang') ? 'terang' : 'gelap')"); },
                "Ganti tema terang/gelap"
            }
            Link { class: "row", to: Route::Local {},
                strong { "File dari HP" }
                small { "Video, subtitle, manga" }
            }
            input { r#type: "search", placeholder: "Cari judul",
                oninput: move |e| q.set(e.value()) }
            div { class: "servers kinds",
                for (value, label) in [("", "Semua"), ("anime", "Anime"), ("manga", "Manga"), ("manhwa", "Manhwa"), ("manhua", "Manhua")] {
                    button { key: "{label}", class: if kind() == value { "on" } else { "" },
                        onclick: move |_| kind.set(value), "{label}" }
                }
            }
            div { class: "servers",
                for g in tags {
                    button { key: "{g}", class: if genre() == g { "on" } else { "" },
                        onclick: {
                            let g = g.clone();
                            move |_| {
                                let next = if genre() == g { String::new() } else { g.clone() };
                                genre.set(next);
                            }
                        },
                        "{g}"
                    }
                }
            }
            if q().is_empty() && kind().is_empty() && genre().is_empty() {
                for r in [synced()] {
                    div { key: "{r}",
                        Shelf { title: "Bookmark", name: "bookmark", max: 50 }
                        Shelf { title: "Terakhir dibuka", name: "riwayat", max: 5 }
                    }
                }
                Downloads {}
                Recommend {}
                h2 { "Katalog" }
            }
            {body}
            Notif {}
            discover::Discover {}
            Account { on_sync: move |_| synced += 1 }
        }
    }
}

#[component]
fn AnimePage(id: String) -> Element {
    // Dikunci per judul: membuka "Judul serupa" harus memuat ulang data.
    rsx! {
        for k in [id.clone()] {
            AnimeDetail { key: "{k}", id: id.clone() }
        }
    }
}

// Rekomendasi di Home: judul serupa dengan yang terakhir dibuka.
#[component]
fn Recommend() -> Element {
    let res = use_resource(move || library("riwayat", None, "get"));
    let last = res.read().as_ref().and_then(|list| list.first().cloned());
    rsx! {
        if let Some(s) = last {
            Similar { id: s.id.clone(), heading: format!("Karena kamu membuka {}", s.title) }
        }
    }
}

#[component]
fn Similar(id: String, heading: String) -> Element {
    let res = use_resource(move || {
        let id = id.clone();
        async move { get::<Vec<Anime>>(&format!("/catalog/{id}/similar"), &[]).await }
    });
    // Bagian tambahan: bila gagal atau kosong, cukup tidak ditampilkan.
    let items = match &*res.read() { Some(Ok(v)) => v.clone(), _ => Vec::new() };
    rsx! {
        if !items.is_empty() {
            h2 { "{heading}" }
            for a in items {
                Link { key: "{a.id}", class: "row", to: Route::AnimePage { id: a.id.clone() },
                    strong { "{a.title}" }
                    small { "{a.kind}" }
                }
            }
        }
    }
}

#[derive(serde::Deserialize, Clone, Copy)]
struct Rating { average: f64, count: u32, mine: Option<u8> }

// score None = ambil nilai; Some = simpan nilai saya. bool: sedang masuk akun.
async fn rating(id: &str, score: Option<u8>) -> Option<(Rating, bool)> {
    let token = auth_store("token", String::new()).await;
    let client = reqwest::Client::new();
    let url = format!("{API}/catalog/{id}/rating");
    let mut req = match score { Some(s) => client.put(url).json(&s), None => client.get(url) };
    if !token.is_empty() {
        req = req.bearer_auth(&token);
    }
    let value = req.send().await.ok()?.error_for_status().ok()?.json().await.ok()?;
    Some((value, !token.is_empty()))
}

#[component]
fn Stars(id: String) -> Element {
    let mut state = use_signal(|| None::<(Rating, bool)>);
    let mut note = use_signal(|| "");
    let first = id.clone();
    use_future(move || {
        let id = first.clone();
        async move {
            if API != "demo" {
                state.set(rating(&id, None).await);
            }
        }
    });
    let Some((r, signed_in)) = state() else { return rsx! {} };
    rsx! {
        if r.count == 0 {
            p { "Belum ada nilai." }
        } else {
            p { "★ {r.average:.1} dari {r.count} penilai" }
        }
        if signed_in {
            div { class: "servers stars",
                for s in 1..=5u8 {
                    button { key: "{s}", class: if r.mine == Some(s) { "on" } else { "" },
                        onclick: {
                            let id = id.clone();
                            move |_| {
                                let id = id.clone();
                                spawn(async move {
                                    match rating(&id, Some(s)).await {
                                        Some(v) => { state.set(Some(v)); note.set(""); }
                                        None => note.set("Nilai gagal disimpan. Coba masuk ulang."),
                                    }
                                });
                            }
                        },
                        "{s} ★"
                    }
                }
            }
        } else {
            small { "Masuk di Home untuk memberi nilai." }
        }
        if !note().is_empty() {
            p { "{note}" }
        }
    }
}

#[component]
fn AnimeDetail(id: String) -> Element {
    let mut data = use_resource(move || {
        let id = id.clone();
        async move { get::<Detail>(&format!("/catalog/{id}"), &[]).await }
    });
    let mut marks = use_signal(Vec::<Saved>::new);
    let mut opened = use_signal(Vec::<Saved>::new);
    use_effect(move || {
        if let Some(Ok(d)) = &*data.read() {
            let (id, total) = (d.anime.id.clone(), d.episodes.len());
            spawn(async move { seen(&id, Some(total)).await; });
        }
    });
    use_effect(move || {
        let item = match &*data.read() {
            Some(Ok(d)) => Saved { id: d.anime.id.clone(), title: d.anime.title.clone() },
            _ => return,
        };
        let name = format!("eps:{}", item.id);
        spawn(async move {
            library("riwayat", Some(item), "add").await;
            marks.set(library("bookmark", None, "get").await);
            opened.set(library(name, None, "get").await);
        });
    });
    let body = match &*data.read() {
        None => rsx! { p { class: "load", "Sebentar, sedang disiapkan…" } },
        Some(Err(e)) => rsx! { Failure { message: e.clone(), retry: move |_| data.restart() } },
        Some(Ok(d)) => rsx! {
            h1 { "{d.anime.title}" }
            {
                let item = Saved { id: d.anime.id.clone(), title: d.anime.title.clone() };
                let on = marks.read().iter().any(|m| m.id == item.id);
                rsx! {
                    button { class: if on { "on" } else { "" },
                        onclick: move |_| {
                            let item = item.clone();
                            spawn(async move {
                                marks.set(library("bookmark", Some(item), "toggle").await);
                            });
                        },
                        if on { "Tersimpan" } else { "Bookmark" }
                    }
                }
            }
            p { "{d.anime.synopsis}" }
            Stars { id: d.anime.id.clone() }
            if let Some(e) = d.episodes.iter().find(|e| opened.read().first().is_some_and(|s| s.id == e.id)) {
                Link { class: "row on", to: route_to(&d.anime.id, e, d.anime.kind != "anime"),
                    strong { "Lanjutkan" }
                    small { if d.anime.kind == "anime" { "Episode {e.number}" } else { "Bab {e.number}" } }
                }
            }
            for e in d.episodes.iter() {
                Link { key: "{e.id}", class: "row", to: route_to(&d.anime.id, e, d.anime.kind != "anime"),
                    strong { if d.anime.kind == "anime" { "Episode {e.number}" } else { "Bab {e.number}" } }
                    small {
                        if opened.read().iter().any(|s| s.id == e.id) { "✓ Sudah dibuka" }
                        else if d.anime.kind == "anime" { "Putar" }
                        else { "Baca" }
                    }
                }
                if e.downloadable && d.anime.kind != "anime" {
                    Download { item: Offline { id: e.id.clone(), anime: d.anime.id.clone(), title: d.anime.title.clone(), number: e.number } }
                }
            }
            Comments { id: d.anime.id.clone() }
            Similar { id: d.anime.id.clone(), heading: "Judul serupa".to_string() }
        },
    };
    rsx! { main { Back {} {body} } }
}

// Tombol ke episode/bab sebelah. Pakai replace agar tombol Kembali tetap ke halaman judul.
#[component]
fn Jump(label: &'static str, to: Route) -> Element {
    rsx! {
        button {
            onclick: move |_| {
                document::eval("window.aniReadStop?.(); window.scrollTo(0, 0)");
                navigator().replace(to.clone());
            },
            "{label}"
        }
    }
}

#[component]
fn Neighbors(anime: String, ep: String, reader: bool) -> Element {
    let id = anime.clone();
    let data = use_resource(move || {
        let id = id.clone();
        async move { get::<Detail>(&format!("/catalog/{id}"), &[]).await }
    });
    let (mut prev, mut next) = (None, None);
    if let Some(Ok(d)) = &*data.read() {
        if let Some(i) = d.episodes.iter().position(|e| e.id == ep) {
            let route = |e: &Episode| route_to(&anime, e, reader);
            prev = i.checked_sub(1).map(|j| route(&d.episodes[j]));
            next = d.episodes.get(i + 1).map(&route);
        }
    }
    rsx! {
        div { class: "servers",
            if let Some(to) = prev {
                Jump { label: "‹ Sebelumnya", to: to }
            }
            if let Some(to) = next {
                Jump { label: "Berikutnya ›", to: to }
            }
        }
    }
}

// Dikunci per episode: pindah episode membuat ulang layar, jadi status lama tidak terbawa.
#[component]
fn Player(anime: String, ep: String, number: u32) -> Element {
    rsx! {
        for k in [ep.clone()] {
            PlayerPage { key: "{k}", anime: anime.clone(), ep: ep.clone(), number: number }
        }
    }
}

#[component]
fn Notif() -> Element {
    let mut state = use_signal(String::new);
    use_future(move || async move {
        let mut eval = document::eval(include_str!("notif.js"));
        while let Ok(now) = eval.recv::<String>().await {
            state.set(now);
        }
    });
    let text = match state().as_str() {
        "on" => "Notifikasi episode baru: aktif",
        "off" => "Notifikasi episode baru: mati",
        "blocked" => "Notifikasi diblokir. Izinkan di Pengaturan Android > Aplikasi > AniNusa.",
        _ => "Notifikasi episode baru: hanya di Android",
    };
    rsx! {
        div { id: "notif",
            small { "{text}" }
            if state() == "off" {
                button { onclick: move |_| { document::eval("window.AniNative.enable()"); }, "Nyalakan notifikasi" }
            } else if !state().is_empty() {
                button { onclick: move |_| { document::eval("window.AniNative.disable()"); }, "Matikan" }
            }
        }
    }
}

// Lompat 10 detik dan kecepatan putar untuk video di #stage.
#[component]
fn Controls() -> Element {
    let run = |code: String| {
        document::eval(&format!("const v = document.querySelector('#stage video'); if (v) v.{code};"));
    };
    rsx! {
        div { class: "servers",
            button { onclick: move |_| run("currentTime -= 10".into()), "−10 dtk" }
            button { onclick: move |_| run("currentTime += 10".into()), "+10 dtk" }
            for speed in ["1", "1.25", "1.5", "2"] {
                button { key: "{speed}", onclick: move |_| run(format!("playbackRate = {speed}")), "{speed}×" }
            }
        }
    }
}

#[component]
fn PlayerPage(anime: String, ep: String, number: u32) -> Element {
    use_opened(&anime, &ep);
    let id = ep.clone();
    let mut urls = use_resource(move || {
        let ep = ep.clone();
        async move { get::<Vec<String>>(&format!("/episodes/{ep}/mirrors"), &[]).await }
    });
    let body = match &*urls.read() {
        None => rsx! { p { class: "load", "Sebentar, sedang disiapkan…" } },
        Some(Err(e)) => rsx! { Failure { message: e.clone(), retry: move |_| urls.restart() } },
        Some(Ok(m)) => rsx! { Video { ep: id.clone(), mirrors: m.clone() } },
    };
    rsx! {
        main {
            Back {}
            h1 { "Episode {number}" }
            {body}
            Controls {}
            Neighbors { anime: anime.clone(), ep: id.clone(), reader: false }
        }
    }
}

#[component]
fn Reader(anime: String, ep: String, number: u32) -> Element {
    rsx! {
        for k in [ep.clone()] {
            ReaderPage { key: "{k}", anime: anime.clone(), ep: ep.clone(), number: number }
        }
    }
}

#[component]
fn ReaderPage(anime: String, ep: String, number: u32) -> Element {
    use_opened(&anime, &ep);
    let id = ep.clone();
    let current = ep.clone();
    let mut pages = use_resource(move || {
        let ep = ep.clone();
        async move {
            if let Some(saved) = offline::<Vec<String>>("get", &ep, ()).await {
                return Ok(saved);
            }
            get::<Vec<String>>(&format!("/episodes/{ep}/pages"), &[]).await
        }
    });
    use_effect(move || {
        if matches!(&*pages.read(), Some(Ok(_))) {
            let eval = document::eval(include_str!("reader.js"));
            let _ = eval.send(id.clone());
        }
    });
    use_drop(|| {
        document::eval("window.aniReadStop?.()");
    });
    let body = match &*pages.read() {
        None => rsx! { p { class: "load", "Sebentar, sedang disiapkan…" } },
        Some(Err(e)) => rsx! { Failure { message: e.clone(), retry: move |_| pages.restart() } },
        Some(Ok(list)) => rsx! {
            for (i, src) in list.iter().enumerate() {
                img { key: "{i}", class: "page", src: "{src}", alt: "Halaman {i + 1}", loading: "lazy" }
            }
        },
    };
    rsx! {
        main {
            Back {}
            h1 { "Bab {number}" }
            {body}
            Neighbors { anime: anime.clone(), ep: current.clone(), reader: true }
        }
    }
}

#[component]
fn Video(ep: String, mirrors: Vec<String>) -> Element {
    let mut now = use_signal(|| 0usize);
    let mut failed = use_signal(Vec::<usize>::new);
    let total = mirrors.len();
    let dead = failed.read().len() >= total;

    // Berjalan ulang setiap kali server dipilih (otomatis atau manual).
    use_effect(move || {
        let i = now();
        let Some(src) = mirrors.get(i).cloned() else { return };
        let episode = ep.clone();
        spawn(async move {
            let mut eval = document::eval(include_str!("player.js"));
            if eval.send((src, episode)).is_err() {
                return;
            }
            if let Ok(true) = eval.recv::<bool>().await {
                if !failed.read().contains(&i) {
                    failed.write().push(i);
                }
                let next = next_server(total, i, &failed.read());
                if let Some(n) = next {
                    now.set(n);
                }
            }
        });
    });
    use_drop(|| {
        document::eval("window.aniStop?.()");
    });

    rsx! {
        // Layar penuh bawaan tidak jalan di Android (wry), jadi dibuat lewat CSS.
        div { id: "stage",
            video { id: "player", controls: true, "playsinline": "true", "controlslist": "nofullscreen" }
            button {
                onclick: move |_| {
                    document::eval("document.getElementById('stage').classList.toggle('full')");
                },
            }
        }
        if dead {
            p { "Semua server gagal. Periksa koneksi, lalu buka ulang episode ini." }
        }
        div { class: "servers",
            for (i, n) in (0..total).map(|i| (i, i + 1)) {
                button { key: "{i}", class: if now() == i { "on" } else { "" },
                    onclick: move |_| {
                        failed.write().clear();
                        now.set(i);
                    },
                    "Server {n}"
                }
            }
        }
    }
}

async fn auth_store(cmd: &'static str, value: String) -> String {
    let mut eval = document::eval(include_str!("login.js"));
    if eval.send((cmd, value)).is_err() {
        return String::new();
    }
    let out = eval.recv().await;
    let _ = eval.send(true);
    out.unwrap_or_default()
}

async fn sync_library(token: &str, owner: &str) -> &'static str {
    let fail = "Bookmark dan riwayat belum tersinkron.";
    // Tanpa tahu akunnya, jangan kirim apa pun.
    if owner.is_empty() {
        return fail;
    }
    for (name, path) in [("bookmark", "bookmarks"), ("riwayat", "history")] {
        let mut eval = document::eval(include_str!("sync.js"));
        if eval.send((owner, name)).is_err() {
            return fail;
        }
        let Ok(local) = eval.recv::<String>().await else { return fail };
        let res = reqwest::Client::new().post(format!("{API}/me/{path}")).bearer_auth(token)
            .header("content-type", "application/json").body(local)
            .send().await.and_then(|r| r.error_for_status());
        let reply = match res { Ok(r) => r.text().await.unwrap_or_default(), Err(_) => String::new() };
        let failed = reply.is_empty();
        let _ = eval.send(reply);
        let _ = eval.recv::<String>().await;
        let _ = eval.send(true);
        if failed {
            return fail;
        }
    }
    "Bookmark dan riwayat tersinkron."
}

async fn email(token: &str) -> Result<String, reqwest::Error> {
    let req = reqwest::Client::new().get(format!("{API}/me")).bearer_auth(token);
    req.send().await?.error_for_status()?.json().await
}

async fn exchange(code: &str, verifier: &str) -> Result<String, reqwest::Error> {
    #[derive(serde::Deserialize)]
    struct Session {
        session: String,
    }
    let body = serde_json::json!({ "code": code, "verifier": verifier });
    let req = reqwest::Client::new().post(format!("{API}/auth/exchange")).json(&body);
    let s: Session = req.send().await?.error_for_status()?.json().await?;
    Ok(s.session)
}

// Login tanpa deep link: browser menampilkan kode, pengguna menempelkannya di sini.
#[component]
fn Account(on_sync: EventHandler<()>) -> Element {
    let mut sure = use_signal(|| false);
    let mut user = use_signal(String::new);
    let mut url = use_signal(String::new);
    let mut code = use_signal(String::new);
    let mut note = use_signal(|| "");
    use_future(move || async move {
        if API == "demo" {
            return;
        }
        let token = auth_store("token", String::new()).await;
        if token.is_empty() {
            // Login yang belum selesai (pindah halaman atau app ditutup) dilanjutkan.
            let c = auth_store("pending", String::new()).await;
            if !c.is_empty() {
                url.set(format!("{API}/auth/google/start?challenge={c}"));
            }
            return;
        }
        match email(&token).await {
            Ok(e) => {
                note.set(sync_library(&token, &e).await);
                user.set(e);
                on_sync.call(());
            }
            Err(e) if e.status() == Some(reqwest::StatusCode::UNAUTHORIZED) => {
                auth_store("clear", String::new()).await;
            }
            Err(_) => note.set("Akun tidak bisa diperiksa. Cek koneksi."),
        }
    });
    rsx! {
        section {
            if API == "demo" {
                small { "Login Google butuh server (sekarang mode demo)." }
            } else if !user().is_empty() {
                p { "Masuk sebagai {user}" }
                button {
                    onclick: move |_| {
                        spawn(async move {
                            auth_store("clear", String::new()).await;
                            user.set(String::new());
                        });
                    },
                    "Keluar"
                }
                if sure() {
                    p { "Hapus akun beserta bookmark, riwayat, nilai, dan komentar Anda di server? Tidak bisa dibatalkan." }
                    button {
                        onclick: move |_| {
                            spawn(async move {
                                let token = auth_store("token", String::new()).await;
                                let res = reqwest::Client::new().delete(format!("{API}/me"))
                                    .bearer_auth(token).send().await.and_then(|r| r.error_for_status());
                                if res.is_ok() {
                                    document::eval("localStorage.removeItem('aninusa:bookmark'); localStorage.removeItem('aninusa:riwayat'); localStorage.removeItem('aninusa:pemilik')");
                                    auth_store("clear", String::new()).await;
                                    user.set(String::new());
                                    note.set("Akun dihapus.");
                                    on_sync.call(());
                                } else {
                                    note.set("Gagal menghapus. Cek koneksi lalu coba lagi.");
                                }
                                sure.set(false);
                            });
                        },
                        "Ya, hapus"
                    }
                    button { onclick: move |_| sure.set(false), "Batal" }
                } else {
                    button { onclick: move |_| sure.set(true), "Hapus akun" }
                }
            } else if url().is_empty() {
                button {
                    onclick: move |_| {
                        spawn(async move {
                            let c = auth_store("start", String::new()).await;
                            if !c.is_empty() {
                                note.set("");
                                url.set(format!("{API}/auth/google/start?challenge={c}"));
                            }
                        });
                    },
                    "Masuk dengan Google"
                }
            } else {
                a { href: "{url}", "1. Buka halaman login Google" }
                small { "Tidak terbuka? Salin alamat ini ke browser: {url}" }
                input { placeholder: "2. Tempel kode di sini", oninput: move |e| code.set(e.value()) }
                button {
                    onclick: move |_| {
                        spawn(async move {
                            let verifier = auth_store("verifier", String::new()).await;
                            match exchange(code().trim(), &verifier).await {
                                Ok(token) => {
                                    auth_store("save", token.clone()).await;
                                    let who = email(&token).await.unwrap_or_default();
                                    user.set(who.clone());
                                    url.set(String::new());
                                    note.set(sync_library(&token, &who).await);
                                    on_sync.call(());
                                }
                                Err(_) => note.set("Gagal. Cek koneksi, atau tekan Batal lalu ulangi."),
                            }
                        });
                    },
                    "3. Selesai"
                }
                button {
                    onclick: move |_| {
                        url.set(String::new());
                        spawn(async move {
                            auth_store("cancel", String::new()).await;
                        });
                    },
                    "Batal"
                }
            }
            if !note().is_empty() {
                p { "{note}" }
            }
            if API != "demo" {
                a { href: format!("{API}/privasi"), "Kebijakan Privasi" }
                a { href: format!("{API}/syarat"), "Syarat Penggunaan" }
            }
        }
    }
}

#[derive(Clone, serde::Deserialize)]
struct Comment {
    id: i64,
    author: String,
    body: String,
    mine: bool,
    can_delete: bool,
}

async fn has_blocks(token: &str) -> Result<bool, reqwest::Error> {
    let req = reqwest::Client::new().get(format!("{API}/me/blocks")).bearer_auth(token);
    req.send().await?.error_for_status()?.json().await
}

async fn comments(id: &str, token: &str) -> Result<Vec<Comment>, reqwest::Error> {
    let mut req = reqwest::Client::new().get(format!("{API}/catalog/{id}/comments"));
    if !token.is_empty() {
        req = req.bearer_auth(token);
    }
    req.send().await?.error_for_status()?.json().await
}

// Kirim aksi komentar, tampilkan hasilnya, lalu muat ulang daftar.
fn comment_action(
    req: reqwest::RequestBuilder,
    token: String,
    done: &'static str,
    clear: Option<Signal<String>>,
    mut note: Signal<&'static str>,
    mut list: Resource<Option<Vec<Comment>>>,
) {
    spawn(async move {
        let res = req.bearer_auth(token).send().await.and_then(|r| r.error_for_status());
        note.set(match res {
            Ok(_) => {
                if let Some(mut draft) = clear {
                    draft.set(String::new());
                    document::eval("document.getElementById('komentar').value = ''");
                }
                list.restart();
                done
            }
            Err(e) if e.status() == Some(reqwest::StatusCode::TOO_MANY_REQUESTS) => {
                "Tunggu 30 detik sebelum berkomentar lagi."
            }
            Err(e) if e.status() == Some(reqwest::StatusCode::FORBIDDEN) => {
                "Akun ini diblokir dari berkomentar."
            }
            Err(_) => "Gagal. Cek koneksi atau masuk ulang.",
        });
    });
}

#[component]
fn Comments(id: String) -> Element {
    let mut token = use_signal(String::new);
    let mut draft = use_signal(String::new);
    let note = use_signal(|| "");
    // Aturan disetujui sekali per perangkat; ganti "v2" bila isinya berubah.
    let mut rules = use_resource(|| library("aturan", None, "get"));
    let agreed = rules.read().as_ref().is_some_and(|l| l.iter().any(|x| x.id == "v2"));
    let mut blocked = use_signal(|| false);
    let anime = id.clone();
    let mut list = use_resource(move || {
        let anime = anime.clone();
        async move {
            if API == "demo" {
                return None;
            }
            let t = auth_store("token", String::new()).await;
            token.set(t.clone());
            if !t.is_empty() {
                blocked.set(has_blocks(&t).await.unwrap_or(false));
            }
            comments(&anime, &t).await.ok()
        }
    });
    if API == "demo" {
        return rsx! {};
    }
    let state = list.read().as_ref().cloned();
    let body = match state {
        None => rsx! { p { class: "load", "Mengambil komentar…" } },
        Some(None) => rsx! {
            p { "Komentar gagal dimuat." }
            button { onclick: move |_| list.restart(), "Coba lagi" }
        },
        Some(Some(items)) if items.is_empty() => rsx! { p { "Belum ada komentar." } },
        Some(Some(items)) => rsx! {
            for c in items {
                div { key: "{c.id}", class: "comment",
                    small { "{c.author}" }
                    p { "{c.body}" }
                    if c.can_delete {
                        button {
                            onclick: move |_| {
                                let req = reqwest::Client::new().delete(format!("{API}/comments/{}", c.id));
                                comment_action(req, token(), "Komentar dihapus.", None, note, list);
                            },
                            "Hapus"
                        }
                    }
                    if !c.mine && !token().is_empty() {
                        button {
                            onclick: move |_| {
                                let req = reqwest::Client::new().post(format!("{API}/comments/{}/report", c.id));
                                comment_action(req, token(), "Laporan diterima.", None, note, list);
                            },
                            "Lapor"
                        }
                        button {
                            onclick: move |_| {
                                let req = reqwest::Client::new().post(format!("{API}/comments/{}/report-user", c.id));
                                comment_action(req, token(), "Laporan pengguna diterima.", None, note, list);
                            },
                            "Lapor pengguna"
                        }
                        button {
                            onclick: move |_| {
                                let req = reqwest::Client::new().post(format!("{API}/comments/{}/block", c.id));
                                comment_action(req, token(), "Penulis diblokir.", None, note, list);
                            },
                            "Blokir"
                        }
                    }
                }
            }
        },
    };
    rsx! {
        section {
            h2 { "Komentar" }
            if token().is_empty() {
                small { "Masuk di Home untuk berkomentar." }
            } else if !agreed {
                p { "Aturan komentar: dilarang pelecehan atau ancaman, ujaran kebencian, konten seksual, spam, tautan bajakan, dan konten ilegal. Komentar yang melanggar bisa dihapus." }
                a { href: format!("{API}/syarat"), "Baca Syarat Penggunaan" }
                button {
                    onclick: move |_| {
                        spawn(async move {
                            let item = Saved { id: "v2".to_string(), title: String::new() };
                            library("aturan", Some(item), "add").await;
                            rules.restart();
                        });
                    },
                    "Saya setuju"
                }
            } else {
                input { id: "komentar", maxlength: "500", placeholder: "Tulis komentar",
                    oninput: move |e| draft.set(e.value()) }
                button {
                    onclick: move |_| {
                        let url = format!("{API}/catalog/{id}/comments");
                        let req = reqwest::Client::new().post(url).json(&draft());
                        comment_action(req, token(), "Komentar terkirim.", Some(draft), note, list);
                    },
                    "Kirim"
                }
            }
            if !note().is_empty() {
                p { "{note}" }
            }
            {body}
            if !token().is_empty() && blocked() {
                button {
                    onclick: move |_| {
                        let req = reqwest::Client::new().delete(format!("{API}/me/blocks"));
                        comment_action(req, token(), "Semua blokir dibuka.", None, note, list);
                    },
                    "Buka semua blokir"
                }
            }
        }
    }
}
