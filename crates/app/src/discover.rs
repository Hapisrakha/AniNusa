// Tren & rekomendasi dari AniList (metadata saja); tonton/baca lewat layanan resmi.
use dioxus::prelude::*;
use serde_json::{json, Value};

const ANILIST: &str = match option_env!("ANINUSA_ANILIST") { Some(v) => v, None => "https://graphql.anilist.co" };
const RAILS: [(&str, &str, &str); 5] = [
    ("tren", "Anime sedang tren", "type:ANIME,sort:TRENDING_DESC"),
    ("top", "Disarankan: anime skor tertinggi", "type:ANIME,sort:SCORE_DESC"),
    ("manga", "Manga tren (Jepang)", "type:MANGA,countryOfOrigin:\"JP\",sort:TRENDING_DESC"),
    ("manhwa", "Manhwa tren (Korea)", "type:MANGA,countryOfOrigin:\"KR\",sort:TRENDING_DESC"),
    ("manhua", "Manhua tren (China)", "type:MANGA,countryOfOrigin:\"CN\",sort:TRENDING_DESC"),
];

async fn load() -> Result<Value, reqwest::Error> {
    let parts: String = RAILS.iter().map(|(k, _, f)| format!(
        "{k}:Page(perPage:12){{media({f},isAdult:false){{id type title{{romaji english}} coverImage{{large}} averageScore genres siteUrl externalLinks{{site url type}}}}}} ")).collect();
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |t| t.as_secs());
    let air = format!("air:Page(perPage:25){{airingSchedules(airingAt_greater:{},airingAt_lesser:{now},sort:TIME_DESC){{episode media{{id isAdult title{{romaji english}} siteUrl}}}}}}", now.saturating_sub(86400));
    let v: Value = reqwest::Client::new().post(ANILIST).json(&json!({ "query": format!("{{{parts}{air}}}") }))
        .send().await?.error_for_status()?.json().await?;
    Ok(v["data"].clone())
}

// Unggahan terbaru kanal resmi (RSS publik YouTube): (id video, judul).
const FEED: &str = match option_env!("ANINUSA_FEED") { Some(v) => v, None => "https://www.youtube.com/feeds/videos.xml?channel_id=UCxxnxya_32jcKj4yN1_kD7A" };

async fn latest() -> Result<Vec<(String, String)>, reqwest::Error> {
    let xml = reqwest::get(FEED).await?.error_for_status()?.text().await?;
    let tag = |e: &str, t: &str| e.split(&format!("<{t}>")).nth(1).and_then(|x| x.split('<').next()).unwrap_or("").to_string();
    Ok(xml.split("<entry>").skip(1)
        .map(|e| (tag(e, "yt:videoId"), tag(e, "title").replace("&quot;", "\"").replace("&#39;", "'").replace("&amp;", "&")))
        .filter(|(id, t)| !id.is_empty() && !t.to_lowercase().contains("#shorts")).collect())
}

const EMBED: &str = match option_env!("ANINUSA_EMBED") { Some(v) => v, None => "https://www.youtube-nocookie.com/embed/" };

#[component]
fn Latest() -> Element {
    let mut feed = use_resource(latest);
    let mut playing = use_signal(|| None::<(String, String)>);
    let mut all = use_signal(|| false);
    let body = match &*feed.read() {
        None => rsx! { p { "Memuat episode terbaru…" } },
        Some(Err(_)) => rsx! { p { "Episode terbaru belum bisa dimuat." } button { onclick: move |_| feed.restart(), "Coba lagi" } },
        Some(Ok(list)) => rsx! {
            div { class: "rail",
                for (id, t) in list.clone() {
                    button { key: "{id}", class: "video",
                        onclick: { let v = (id.clone(), t.clone()); move |_| playing.set(Some(v.clone())) },
                        img { src: "https://i.ytimg.com/vi/{id}/mqdefault.jpg", alt: "", loading: "lazy" }
                        span { "{t}" }
                    }
                }
            }
        },
    };
    // Pindah ke video sebelum/sesudahnya dalam daftar.
    let go = move |d: isize| {
        if let Some(Ok(list)) = &*feed.read() {
            let i = playing().and_then(|p| list.iter().position(|x| x.0 == p.0));
            if let Some(v) = i.and_then(|i| list.get(i.wrapping_add_signed(d))) {
                let mut playing = playing;
                playing.set(Some(v.clone()));
            }
        }
    };
    rsx! {
        h2 { "Terbaru dari Muse Indonesia (tonton gratis)" }
        button { onclick: move |_| all.toggle(),
            if all() { "Tutup daftar semua anime" } else { "Putar semua anime Muse Indonesia" } }
        if all() {
            iframe { class: "yt", src: "{EMBED}videoseries?list=UUxxnxya_32jcKj4yN1_kD7A&playsinline=1&rel=0", title: "Semua video Muse Indonesia",
                "allow": "autoplay; encrypted-media; fullscreen; picture-in-picture", "allowfullscreen": "true",
                "referrerpolicy": "strict-origin-when-cross-origin" }
            small { "Pilih episode lewat ikon daftar di pemutar; tombol berikutnya ada di pemutar." }
        }
        a { class: "row", href: "https://www.youtube.com/@MuseIndonesia/playlists", strong { "Pilih judul dan season" } small { "Buka di YouTube" } }
        if let Some((id, t)) = playing() {
            iframe { key: "{id}", class: "yt", src: "{EMBED}{id}?autoplay=1&playsinline=1&rel=0", title: "{t}",
                "allow": "autoplay; encrypted-media; fullscreen; picture-in-picture", "allowfullscreen": "true",
                "referrerpolicy": "strict-origin-when-cross-origin" }
            p { "{t}" }
            div { class: "servers",
                button { onclick: move |_| go(-1), "‹ Video sebelumnya" }
                button { onclick: move |_| go(1), "Video berikutnya ›" }
                button { onclick: move |_| playing.set(None), "Tutup pemutar" }
                a { href: "https://www.youtube.com/watch?v={id}", "Tidak bisa diputar? Buka di YouTube" }
            }
        }
        {body}
    }
}

fn title(m: &Value) -> String {
    m["title"]["english"].as_str().or(m["title"]["romaji"].as_str()).unwrap_or("Tanpa judul").to_string()
}

#[component]
pub fn Discover() -> Element {
    let mut data = use_resource(load);
    let mut open = use_signal(|| None::<Value>);
    let body = match &*data.read() {
        None => rsx! { p { "Memuat tren…" } },
        Some(Err(_)) => rsx! { p { "Tren belum bisa dimuat." } button { onclick: move |_| data.restart(), "Coba lagi" } },
        Some(Ok(d)) => rsx! {
            for (key, label, _) in RAILS {
                h2 { "{label}" }
                div { class: "rail",
                    for m in d[key]["media"].as_array().cloned().unwrap_or_default() {
                        button { key: "{m[\"id\"]}", class: "card",
                            onclick: { let m = m.clone(); move |_| open.set(Some(m.clone())) },
                            img { src: m["coverImage"]["large"].as_str().unwrap_or(""), alt: "", loading: "lazy" }
                            span { "{title(&m)}" }
                            if let Some(s) = m["averageScore"].as_u64() { small { "★ {s}%" } }
                        }
                    }
                }
            }
            h2 { "Tayang 24 jam terakhir (Jepang)" }
            for x in d["air"]["airingSchedules"].as_array().cloned().unwrap_or_default().into_iter().filter(|x| x["media"]["isAdult"] == false) {
                a { class: "row", href: x["media"]["siteUrl"].as_str().unwrap_or(""),
                    strong { "{title(&x[\"media\"])}" }
                    small { "Ep {x[\"episode\"]}" }
                }
            }
            small { "Data tren: AniList" }
        },
    };
    rsx! {
        Latest {}
        h2 { "Tonton resmi" }
        a { class: "row", href: "https://www.vidio.com/watch/2215545-episode-01", strong { "One Piece, episode 1" } small { "Vidio, gratis beriklan" } }
        h2 { "Bab manga terbaru (resmi)" }
        a { class: "row", href: "https://mangaplus.shueisha.co.jp/updates", strong { "MANGA Plus" } small { "Baca" } }
        a { class: "row", href: "https://www.webtoons.com/id/originals", strong { "WEBTOON Indonesia" } small { "Baca" } }
        {body}
        if let Some(m) = open() {
            div { class: "sheet",
                h2 { "{title(&m)}" }
                p { {m["genres"].as_array().map(|g| g.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", ")).unwrap_or_default()} }
                for l in m["externalLinks"].as_array().cloned().unwrap_or_default().into_iter().filter(|l| l["type"] == "STREAMING") {
                    a { href: l["url"].as_str().unwrap_or(""), "Resmi: {l[\"site\"].as_str().unwrap_or(\"\")}" }
                }
                if m["type"] == "ANIME" {
                    a { href: reqwest::Url::parse_with_params("https://www.youtube.com/@MuseIndonesia/search", &[("query", title(&m))]).map(String::from).unwrap_or_default(),
                        "Cari di Muse Indonesia (YouTube)" }
                }
                a { href: m["siteUrl"].as_str().unwrap_or(""), "Info lengkap" }
                button { onclick: move |_| open.set(None), "Tutup" }
            }
        }
    }
}
