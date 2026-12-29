use std::path::PathBuf;

use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use rand::Rng;
use serde_json::json;

use crate::models::{ActivityLog, SiteSetting, User};

const MAX_LOGO_BYTES: u64 = 2 * 1024 * 1024;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateLoaderInput {
    #[serde(default)]
    pub loader_enabled: bool,
    #[validate(required, min_length(3), max_length(40))]
    pub loader_mode: String,
    #[serde(default)]
    pub loader_animation: String,
    #[serde(default)]
    pub loader_title: String,
    #[serde(default)]
    pub loader_subtitle: String,
    #[serde(default)]
    pub reset_logo: bool,
    #[validate(image, max_kilobytes(2048))]
    pub logo_file: Option<UploadedFile>,
}

pub async fn edit() -> laravel::Result<Page> {
    let settings = SiteSetting::current_or_seed().await?;
    Ok(inertia::render(
        "Admin/Beranda/Loader",
        props! {
            settings,
        },
    ))
}

pub async fn update_settings(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<UpdateLoaderInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();
    let mut settings = SiteSetting::current_or_seed().await?;

    let mode = match form.loader_mode.trim().to_ascii_lowercase().as_str() {
        "custom_logo" => "custom_logo".to_owned(),
        _ => "elephant_barbell".to_owned(),
    };

    let animation = match form.loader_animation.trim().to_ascii_lowercase().as_str() {
        "pulse" => "pulse".to_owned(),
        "bounce" => "bounce".to_owned(),
        "spin_ring" => "spin_ring".to_owned(),
        _ => "float".to_owned(),
    };

    let title = {
        let s = sanitize(&form.loader_title, 120);
        if s.is_empty() {
            "BAPPERIDA Kabupaten Pringsewu".to_owned()
        } else {
            s
        }
    };

    let subtitle = {
        let s = sanitize(&form.loader_subtitle, 180);
        if s.is_empty() {
            "Memuat Portal Perencanaan, Riset & Inovasi Daerah...".to_owned()
        } else {
            s
        }
    };

    let mut logo_path = settings.loader_logo_path.clone();
    if form.reset_logo {
        logo_path = None;
    }
    if let Some(file) = form.logo_file {
        logo_path = Some(save_verified_logo(file).await?);
    }

    // Jika memilih mode custom_logo namun belum ada logo tersimpan, fallback ke elephant_barbell
    let final_mode = if mode == "custom_logo" && logo_path.is_none() {
        "elephant_barbell".to_owned()
    } else {
        mode
    };

    update!(settings {
        loader_enabled: form.loader_enabled,
        loader_mode: final_mode.clone(),
        loader_logo_path: logo_path.clone(),
        loader_animation: animation.clone(),
        loader_title: title.clone(),
        loader_subtitle: subtitle,
        updated_by: Some(user.id),
    })
    .await?;

    let ip = Some(request.ip().to_string());
    let ua = request.header("user-agent").map(|s| {
        let st = s.to_owned();
        if st.len() > 500 { st[..500].to_owned() } else { st }
    });
    ActivityLog::record(
        "site_loader.updated",
        format!(
            "Memperbarui pengaturan Loader Animasi Website (Aktif: {}, Mode: {final_mode}).",
            form.loader_enabled
        ),
        Some(user.id),
        ip,
        ua,
        Some(json!({
            "loader_enabled": form.loader_enabled,
            "loader_mode": final_mode,
            "loader_animation": animation,
            "has_custom_logo": logo_path.is_some(),
        })),
    )
    .await;

    Ok(redirect!(edit).with("status", "Pengaturan Loader Animasi Website berhasil disimpan."))
}

async fn save_verified_logo(file: UploadedFile) -> laravel::Result<String> {
    if file.size() == 0 || file.size() > MAX_LOGO_BYTES {
        invalid!(logo_file => "Ukuran logo loader maksimal 2 MB.");
    }
    let bytes = file.bytes().await?;
    let Some(ext) = detect_safe_logo_extension(&bytes) else {
        invalid!(logo_file => "Format logo tidak valid. Gunakan PNG, WebP, GIF, atau JPG asli.");
    };
    let filename = format!("loader_{}.{ext}", generate_random_hex());
    let dir = PathBuf::from("public").join("uploads").join("loader");
    tokio::fs::create_dir_all(&dir).await?;
    tokio::fs::write(dir.join(&filename), &bytes).await?;
    Ok(format!("/uploads/loader/{filename}"))
}

fn generate_random_hex() -> String {
    let mut rng = rand::rng();
    let bytes: [u8; 16] = rng.random();
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn detect_safe_logo_extension(bytes: &[u8]) -> Option<&'static str> {
    if bytes.len() >= 8 && bytes[..8] == [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A] {
        return Some("png");
    }
    if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
        return Some("jpg");
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some("webp");
    }
    if bytes.len() >= 6 && (&bytes[0..6] == b"GIF89a" || &bytes[0..6] == b"GIF87a") {
        return Some("gif");
    }
    None
}

fn sanitize(raw: &str, max_len: usize) -> String {
    raw.chars()
        .filter(|c| !matches!(c, '<' | '>' | '\0') && !c.is_control())
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(max_len)
        .collect()
}
