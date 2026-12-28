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
    let v: Value = reqwest::Client::new().post(ANILIST).json(&json!({ "query": format!("{{{parts}}}") }))
        .send().await?.error_for_status()?.json().await?;
    Ok(v["data"].clone())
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
            small { "Data tren: AniList" }
        },
    };
    rsx! {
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
