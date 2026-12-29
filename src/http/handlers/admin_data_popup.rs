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

const MAX_POPUP_IMAGE_BYTES: u64 = 5 * 1024 * 1024;
const DEFAULT_POPUP_IMAGE: &str = "/images/layanan/alur-ppid-pringsewu.jpg";

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateDataPopupInput {
    #[serde(default)]
    pub data_request_popup_enabled: bool,
    #[serde(default)]
    pub data_request_popup_title: String,
    #[serde(default)]
    pub data_request_popup_subtitle: String,
    #[serde(default)]
    pub data_request_popup_link_url: Option<String>,
    #[serde(default)]
    pub reset_image: bool,
    #[validate(image, max_kilobytes(5120))]
    pub image_file: Option<UploadedFile>,
}

pub async fn edit() -> laravel::Result<Page> {
    let settings = SiteSetting::current_or_seed().await?;
    Ok(inertia::render(
        "Admin/Layanan/DataPopup",
        props! {
            settings,
        },
    ))
}

pub async fn update_settings(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<UpdateDataPopupInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();
    let mut settings = SiteSetting::current_or_seed().await?;

    let title = {
        let s = sanitize(&form.data_request_popup_title, 140);
        if s.is_empty() {
            "Alur Permohonan Informasi Publik".to_owned()
        } else {
            s
        }
    };

    let subtitle = {
        let s = sanitize(&form.data_request_popup_subtitle, 200);
        if s.is_empty() {
            "PPID Kabupaten Pringsewu — Hotline 0729 7330063".to_owned()
        } else {
            s
        }
    };

    let link_url = form
        .data_request_popup_link_url
        .as_deref()
        .map(str::trim)
        .filter(|s| s.starts_with("https://") || s.starts_with("http://") || s.starts_with('/'))
        .map(|s| s.chars().take(300).collect::<String>());

    let mut image_path = if settings.data_request_popup_image_path.trim().is_empty() {
        DEFAULT_POPUP_IMAGE.to_owned()
    } else {
        settings.data_request_popup_image_path.clone()
    };

    if form.reset_image {
        image_path = DEFAULT_POPUP_IMAGE.to_owned();
    }

    if let Some(file) = form.image_file {
        image_path = save_verified_popup_image(file).await?;
    }

    update!(settings {
        data_request_popup_enabled: form.data_request_popup_enabled,
        data_request_popup_title: title.clone(),
        data_request_popup_subtitle: subtitle,
        data_request_popup_image_path: image_path.clone(),
        data_request_popup_link_url: link_url,
        updated_by: Some(user.id),
    })
    .await?;

    let ip = Some(request.ip().to_string());
    let ua = request.header("user-agent").map(|s| {
        let st = s.to_owned();
        if st.len() > 500 { st[..500].to_owned() } else { st }
    });
    ActivityLog::record(
        "data_request_popup.updated",
        format!(
            "Memperbarui pengaturan Popup Halaman Pengajuan Data (Aktif: {}, Judul: \"{title}\").",
            form.data_request_popup_enabled
        ),
        Some(user.id),
        ip,
        ua,
        Some(json!({
            "enabled": form.data_request_popup_enabled,
            "image_path": image_path,
        })),
    )
    .await;

    Ok(redirect!(edit).with("status", "Pengaturan Popup Pengajuan Data berhasil disimpan."))
}

async fn save_verified_popup_image(file: UploadedFile) -> laravel::Result<String> {
    if file.size() == 0 || file.size() > MAX_POPUP_IMAGE_BYTES {
        invalid!(image_file => "Ukuran gambar popup maksimal 5 MB.");
    }
    let bytes = file.bytes().await?;
    let Some(ext) = detect_safe_image_extension(&bytes) else {
        invalid!(image_file => "Format gambar tidak valid. Gunakan JPG, PNG, atau WebP asli.");
    };
    let filename = format!("popup_ppid_{}.{ext}", generate_random_hex());
    let dir = PathBuf::from("public").join("uploads").join("popup");
    tokio::fs::create_dir_all(&dir).await?;
    tokio::fs::write(dir.join(&filename), &bytes).await?;
    Ok(format!("/uploads/popup/{filename}"))
}

fn generate_random_hex() -> String {
    let mut rng = rand::rng();
    let bytes: [u8; 16] = rng.random();
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn detect_safe_image_extension(bytes: &[u8]) -> Option<&'static str> {
    if bytes.len() >= 8 && bytes[..8] == [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A] {
        return Some("png");
    }
    if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
        return Some("jpg");
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some("webp");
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
