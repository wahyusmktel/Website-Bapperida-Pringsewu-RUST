use std::path::PathBuf;

use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use rand::Rng;
use serde_json::json;

use crate::models::{ActivityLog, HeroSlide, User};

const MAX_IMAGE_BYTES: u64 = 4 * 1024 * 1024; // 4 MB

#[laravel::input]
#[validate(authenticated)]
pub struct HeroSlideInput {
    #[validate(required, min_length(3), max_length(160))]
    pub tag: String,
    #[validate(required, min_length(3), max_length(255))]
    pub title: String,
    #[validate(required, min_length(3), max_length(255))]
    pub highlight: String,
    #[validate(required, min_length(10), max_length(1000))]
    pub description: String,
    #[validate(required, min_length(2), max_length(160))]
    pub landmark: String,
    #[serde(default)]
    pub landmark_subtitle: Option<String>,
    #[validate(required, min_length(2), max_length(120))]
    pub landmark_badge: String,
    #[serde(default)]
    pub primary_cta_label: Option<String>,
    #[serde(default)]
    pub primary_cta_href: Option<String>,
    #[serde(default)]
    pub secondary_cta_label: Option<String>,
    #[serde(default)]
    pub secondary_cta_href: Option<String>,
    #[serde(default)]
    pub quick_stat_label: Option<String>,
    #[serde(default)]
    pub quick_stat_value: Option<String>,
    #[serde(default)]
    pub quick_stat_desc: Option<String>,
    #[serde(default)]
    pub sort_order: i32,
    #[serde(default)]
    pub is_active: bool,
    #[validate(image, max_kilobytes(4096))]
    pub image: Option<UploadedFile>,
}

pub async fn index(_user: Authenticated<User>) -> laravel::Result<Page> {
    HeroSlide::seed_defaults_if_empty().await?;

    let slides = HeroSlide::query()
        .filter(HeroSlide::deleted_at.is_null())
        .order_by(HeroSlide::sort_order.asc())
        .order_by(HeroSlide::created_at.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "Admin/Beranda/HeroSlides",
        props! { slides },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<HeroSlideInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();

    let Some(file) = form.image else {
        invalid!(image => "Gambar latar hero slider wajib diunggah (JPG, PNG, atau WebP, maks 4 MB).");
    };

    let image_path = save_verified_hero_image(file).await?;
    let primary_cta_href = sanitize_safe_url(form.primary_cta_href.as_deref());
    if form.primary_cta_href.as_deref().is_some_and(|v| !v.trim().is_empty())
        && primary_cta_href.is_none()
    {
        invalid!(primary_cta_href => "Tautan tombol utama harus diawali /, #, https://, atau http://");
    }

    let secondary_cta_href = sanitize_safe_url(form.secondary_cta_href.as_deref());
    if form.secondary_cta_href.as_deref().is_some_and(|v| !v.trim().is_empty())
        && secondary_cta_href.is_none()
    {
        invalid!(secondary_cta_href => "Tautan tombol sekunder harus diawali /, #, https://, atau http://");
    }

    let title = sanitize_plain_text(&form.title, 255);
    let created = create!(HeroSlide {
        tag: sanitize_plain_text(&form.tag, 160),
        title: title.clone(),
        highlight: sanitize_plain_text(&form.highlight, 255),
        description: sanitize_plain_text(&form.description, 1000),
        landmark: sanitize_plain_text(&form.landmark, 160),
        landmark_subtitle: sanitize_optional_text(form.landmark_subtitle.as_deref(), 255),
        landmark_badge: sanitize_plain_text(&form.landmark_badge, 120),
        image_path: image_path.clone(),
        primary_cta_label: sanitize_optional_text(form.primary_cta_label.as_deref(), 100),
        primary_cta_href,
        secondary_cta_label: sanitize_optional_text(form.secondary_cta_label.as_deref(), 100),
        secondary_cta_href,
        quick_stat_label: sanitize_optional_text(form.quick_stat_label.as_deref(), 120),
        quick_stat_value: sanitize_optional_text(form.quick_stat_value.as_deref(), 40),
        quick_stat_desc: sanitize_optional_text(form.quick_stat_desc.as_deref(), 120),
        sort_order: form.sort_order.clamp(0, 9999),
        is_active: form.is_active,
        created_by: Some(user.id),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "hero_slide.created",
        format!("Menambahkan slide hero baru: \"{title}\"."),
        Some(json!({ "id": created.id, "image_path": image_path })),
    )
    .await;

    Ok(redirect!(index).with("status", "Slide hero berhasil ditambahkan."))
}

pub async fn update_item(
    Authenticated(user): Authenticated<User>,
    mut hero_slide: HeroSlide,
    req: ValidRequest<HeroSlideInput>,
) -> laravel::Result<Redirect> {
    if hero_slide.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let (form, request) = req.into_parts();

    let new_image_path = match form.image {
        Some(file) => save_verified_hero_image(file).await?,
        None => hero_slide.image_path.clone(),
    };

    let primary_cta_href = sanitize_safe_url(form.primary_cta_href.as_deref());
    if form.primary_cta_href.as_deref().is_some_and(|v| !v.trim().is_empty())
        && primary_cta_href.is_none()
    {
        invalid!(primary_cta_href => "Tautan tombol utama harus diawali /, #, https://, atau http://");
    }

    let secondary_cta_href = sanitize_safe_url(form.secondary_cta_href.as_deref());
    if form.secondary_cta_href.as_deref().is_some_and(|v| !v.trim().is_empty())
        && secondary_cta_href.is_none()
    {
        invalid!(secondary_cta_href => "Tautan tombol sekunder harus diawali /, #, https://, atau http://");
    }

    let slide_id = hero_slide.id;
    let title = sanitize_plain_text(&form.title, 255);

    update!(hero_slide {
        tag: sanitize_plain_text(&form.tag, 160),
        title: title.clone(),
        highlight: sanitize_plain_text(&form.highlight, 255),
        description: sanitize_plain_text(&form.description, 1000),
        landmark: sanitize_plain_text(&form.landmark, 160),
        landmark_subtitle: sanitize_optional_text(form.landmark_subtitle.as_deref(), 255),
        landmark_badge: sanitize_plain_text(&form.landmark_badge, 120),
        image_path: new_image_path.clone(),
        primary_cta_label: sanitize_optional_text(form.primary_cta_label.as_deref(), 100),
        primary_cta_href,
        secondary_cta_label: sanitize_optional_text(form.secondary_cta_label.as_deref(), 100),
        secondary_cta_href,
        quick_stat_label: sanitize_optional_text(form.quick_stat_label.as_deref(), 120),
        quick_stat_value: sanitize_optional_text(form.quick_stat_value.as_deref(), 40),
        quick_stat_desc: sanitize_optional_text(form.quick_stat_desc.as_deref(), 120),
        sort_order: form.sort_order.clamp(0, 9999),
        is_active: form.is_active,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "hero_slide.updated",
        format!("Memperbarui slide hero: \"{title}\"."),
        Some(json!({ "id": slide_id, "image_path": new_image_path })),
    )
    .await;

    Ok(redirect!(index).with("status", "Slide hero berhasil diperbarui."))
}

pub async fn toggle(
    Authenticated(user): Authenticated<User>,
    mut hero_slide: HeroSlide,
    request: Request,
) -> laravel::Result<Redirect> {
    if hero_slide.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let next_state = !hero_slide.is_active;
    let slide_id = hero_slide.id;
    let title = hero_slide.title.clone();

    update!(hero_slide {
        is_active: next_state,
        updated_by: Some(user.id),
    })
    .await?;

    let status_label = if next_state { "diaktifkan" } else { "dinonaktifkan" };
    record_log(
        &request,
        &user,
        "hero_slide.toggled",
        format!("Slide hero \"{title}\" {status_label}."),
        Some(json!({ "id": slide_id, "is_active": next_state })),
    )
    .await;

    Ok(redirect!(index).with("status", format!("Slide hero berhasil {status_label}.")))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut hero_slide: HeroSlide,
    request: Request,
) -> laravel::Result<Redirect> {
    if hero_slide.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let slide_id = hero_slide.id;
    let title = hero_slide.title.clone();

    // Soft delete sesuai standar Audit IT ISO
    update!(hero_slide {
        is_active: false,
        deleted_at: Some(laravel::now()),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "hero_slide.deleted",
        format!("Menghapus (soft-delete) slide hero: \"{title}\"."),
        Some(json!({ "id": slide_id })),
    )
    .await;

    Ok(redirect!(index).with("status", "Slide hero berhasil dihapus."))
}

/// Upload gambar aman berstandar keamanan tinggi:
/// 1. Cek ukuran byte aktual (maks 4 MB)
/// 2. Inspeksi magic bytes nyata (hanya JPEG, PNG, WebP — tolak SVG/HTML/PHP/skrip)
/// 3. Rename acak UUIDv7 (tidak pernah memakai client_name)
async fn save_verified_hero_image(file: UploadedFile) -> laravel::Result<String> {
    if file.size() == 0 || file.size() > MAX_IMAGE_BYTES {
        invalid!(image => "Ukuran gambar tidak boleh kosong dan maksimal 4 MB.");
    }

    let bytes = file.bytes().await?;
    let detected_ext = detect_safe_image_extension(&bytes);
    let Some(ext) = detected_ext else {
        invalid!(image => "Format file tidak didukung. Hanya gambar JPG, PNG, atau WebP asli yang diperbolehkan.");
    };

    // Double check against framework MIME sniffer as defense-in-depth
    if let Some(mime) = file.content_type()
        && !matches!(mime, "image/jpeg" | "image/png" | "image/webp")
    {
        invalid!(image => "Tipe konten gambar tidak valid (hanya JPG, PNG, WebP).");
    }

    let random_hex = generate_random_hex();
    let filename = format!("hero_{random_hex}.{ext}");
    let dir = PathBuf::from("public").join("uploads").join("hero");
    tokio::fs::create_dir_all(&dir).await?;
    tokio::fs::write(dir.join(&filename), &bytes).await?;

    Ok(format!("/uploads/hero/{filename}"))
}

fn generate_random_hex() -> String {
    let mut rng = rand::rng();
    let random_bytes: [u8; 16] = rng.random();
    random_bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn detect_safe_image_extension(bytes: &[u8]) -> Option<&'static str> {
    // JPEG magic bytes: FF D8 FF
    if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
        return Some("jpg");
    }
    // PNG magic bytes: 89 50 4E 47 0D 0A 1A 0A
    if bytes.len() >= 8 && bytes[..8] == [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A] {
        return Some("png");
    }
    // WebP magic bytes: RIFF....WEBP
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some("webp");
    }
    None
}

fn sanitize_plain_text(raw: &str, max_len: usize) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut in_tag = false;
    for ch in raw.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag && !ch.is_control() => out.push(ch),
            _ if !in_tag && (ch == '\n' || ch == '\r' || ch == '\t') => out.push(' '),
            _ => {}
        }
    }
    out.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(max_len)
        .collect()
}

fn sanitize_optional_text(raw: Option<&str>, max_len: usize) -> Option<String> {
    let cleaned = sanitize_plain_text(raw?, max_len);
    if cleaned.is_empty() {
        None
    } else {
        Some(cleaned)
    }
}

fn sanitize_safe_url(raw: Option<&str>) -> Option<String> {
    let trimmed = raw?.trim();
    if trimmed.is_empty() || trimmed.len() > 500 {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("https://")
        || lower.starts_with("http://")
        || trimmed.starts_with('#')
        || (trimmed.starts_with('/') && !trimmed.starts_with("//"))
    {
        Some(trimmed.to_owned())
    } else {
        None
    }
}

async fn record_log(
    request: &Request,
    user: &User,
    action: &str,
    description: String,
    properties: Option<serde_json::Value>,
) {
    let ip = Some(request.ip().to_string());
    let user_agent = request.header("user-agent").map(|ua| {
        let s = ua.to_owned();
        if s.len() > 500 { s[..500].to_owned() } else { s }
    });

    ActivityLog::record(action, description, Some(user.id), ip, user_agent, properties).await;
}
