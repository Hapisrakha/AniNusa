// Layar Masuk (utama) dan Daftar (terpisah).
use dioxus::prelude::*;

pub static SHOW_LOGIN: GlobalSignal<bool> = Signal::global(|| false);

#[component]
pub fn AuthScreen() -> Element {
    let mut daftar = use_signal(|| false);
    let mut email = use_signal(String::new);
    let mut pass = use_signal(String::new);
    let mut note = use_signal(|| "");
    let submit = move |_| {
        spawn(async move {
            let path = if daftar() { "register" } else { "login" };
            note.set("Memproses…");
            let res = reqwest::Client::new().post(format!("{}/auth/{path}", crate::API))
                .json(&serde_json::json!({ "email": email(), "password": pass() })).send().await;
            match res {
                Ok(r) if r.status().is_success() => match r.json::<String>().await {
                    Ok(token) => { crate::auth_store("save", token).await; *SHOW_LOGIN.write() = false; }
                    Err(_) => note.set("Jawaban server tidak dikenali."),
                },
                Ok(r) => note.set(match r.status().as_u16() {
                    400 => "Isi email yang benar dan kata sandi minimal 8 karakter.",
                    401 => "Email atau kata sandi salah.",
                    403 => "Email ini khusus admin. Daftar dengan email lain.",
                    409 => "Email sudah dipakai. Silakan masuk.",
                    429 => "Terlalu banyak percobaan. Coba lagi 10 menit lagi.",
                    _ => "Server sedang bermasalah.",
                }),
                Err(_) => note.set("Tidak ada koneksi ke server."),
            }
        });
    };
    rsx! {
        main {
            h1 { if daftar() { "Daftar akun" } else { "Masuk" } }
            input { r#type: "email", placeholder: "Email", value: "{email}", oninput: move |e| email.set(e.value()) }
            input { r#type: "password", placeholder: "Kata sandi (min. 8 karakter)", value: "{pass}", oninput: move |e| pass.set(e.value()) }
            div { class: "servers",
                button { class: "on", onclick: submit, if daftar() { "Daftar" } else { "Masuk" } }
                button { onclick: move |_| { daftar.toggle(); note.set(""); },
                    if daftar() { "Sudah punya akun? Masuk" } else { "Belum punya akun? Daftar" } }
                button { onclick: move |_| *SHOW_LOGIN.write() = false, "Lanjut tanpa akun" }
            }
            p { "{note}" }
        }
    }
}
