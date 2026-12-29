use std::path::PathBuf;

use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use rand::Rng;
use serde_json::json;

use crate::models::{ActivityLog, SpmMedia, SpmSector, SpmTrend, User};

const MAX_IMAGE_BYTES: u64 = 4 * 1024 * 1024;

#[laravel::input]
#[validate(authenticated)]
pub struct SpmSectorInput {
    #[validate(required, min_length(2), max_length(40))]
    pub sector_code: String,
    #[validate(required, min_length(3), max_length(200))]
    pub title: String,
    #[serde(default)]
    pub accent_color: String,
    pub achieved_percent: f64,
    pub target_percent: f64,
    pub mutu_percent: f64,
    pub penerima_percent: f64,
    pub data_year: i32,
    #[serde(default)]
    pub lead_opd: String,
    #[validate(required, min_length(10), max_length(1000))]
    pub summary: String,
    #[serde(default)]
    pub service_types: Option<String>,
    #[serde(default)]
    pub sort_order: i32,
    #[serde(default)]
    pub is_active: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SpmTrendInput {
    pub year: i32,
    pub average_index: f64,
    pub target_index: f64,
    #[validate(required, min_length(3), max_length(60))]
    pub category_label: String,
    #[serde(default)]
    pub notes: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SpmMediaInput {
    #[validate(required, min_length(4), max_length(20))]
    pub media_type: String,
    #[serde(default)]
    pub sector_code: String,
    #[validate(required, min_length(3), max_length(200))]
    pub title: String,
    #[serde(default)]
    pub caption: Option<String>,
    #[serde(default)]
    pub youtube_url: Option<String>,
    #[serde(default)]
    pub sort_order: i32,
    #[serde(default)]
    pub is_active: bool,
    #[validate(image, max_kilobytes(4096))]
    pub image_file: Option<UploadedFile>,
}

pub async fn index(_user: Authenticated<User>) -> laravel::Result<Page> {
    SpmSector::seed_defaults_if_empty().await?;

    let sectors = SpmSector::query()
        .filter(SpmSector::deleted_at.is_null())
        .order_by(SpmSector::sort_order.asc())
        .get()
        .await?;

    let trends = SpmTrend::query()
        .filter(SpmTrend::deleted_at.is_null())
        .order_by(SpmTrend::year.desc())
        .get()
        .await?;

    let media = SpmMedia::query()
        .filter(SpmMedia::deleted_at.is_null())
        .order_by(SpmMedia::media_type.asc())
        .order_by(SpmMedia::sort_order.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "Admin/Spm/Index",
        props! {
            sectors,
            trends,
            media,
        },
    ))
}

pub async fn store_sector(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<SpmSectorInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();
    let code = normalize_code(&form.sector_code);
    let title = sanitize(&form.title, 200);
    let accent_color = normalize_hex(&form.accent_color);
    let lead_opd = sanitize(&form.lead_opd, 200);
    let summary = sanitize_body(&form.summary);
    let service_types = form
        .service_types
        .as_deref()
        .map(|s| sanitize_body(s))
        .filter(|s| !s.is_empty());

    let created = create!(SpmSector {
        sector_code: code.to_owned(),
        title: title.clone(),
        accent_color,
        achieved_percent: form.achieved_percent.clamp(0.0, 100.0),
        target_percent: form.target_percent.clamp(0.0, 100.0),
        mutu_percent: form.mutu_percent.clamp(0.0, 100.0),
        penerima_percent: form.penerima_percent.clamp(0.0, 100.0),
        data_year: form.data_year.clamp(2015, 2045),
        lead_opd,
        summary,
        service_types,
        sort_order: form.sort_order,
        is_active: form.is_active,
        created_by: Some(user.id),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "spm_sector.created",
        format!("Menambahkan bidang SPM: \"{title}\"."),
        Some(json!({ "id": created.id, "sector_code": code })),
    )
    .await;

    Ok(redirect!(index).with("status", "Bidang SPM berhasil ditambahkan."))
}

pub async fn update_sector(
    Authenticated(user): Authenticated<User>,
    mut spm_sector: SpmSector,
    req: ValidRequest<SpmSectorInput>,
) -> laravel::Result<Redirect> {
    if spm_sector.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let (form, request) = req.into_parts();
    let sid = spm_sector.id;
    let code = normalize_code(&form.sector_code);
    let title = sanitize(&form.title, 200);
    let accent_color = normalize_hex(&form.accent_color);
    let lead_opd = sanitize(&form.lead_opd, 200);
    let summary = sanitize_body(&form.summary);
    let service_types = form
        .service_types
        .as_deref()
        .map(|s| sanitize_body(s))
        .filter(|s| !s.is_empty());

    update!(spm_sector {
        sector_code: code.to_owned(),
        title: title.clone(),
        accent_color,
        achieved_percent: form.achieved_percent.clamp(0.0, 100.0),
        target_percent: form.target_percent.clamp(0.0, 100.0),
        mutu_percent: form.mutu_percent.clamp(0.0, 100.0),
        penerima_percent: form.penerima_percent.clamp(0.0, 100.0),
        data_year: form.data_year.clamp(2015, 2045),
        lead_opd,
        summary,
        service_types,
        sort_order: form.sort_order,
        is_active: form.is_active,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "spm_sector.updated",
        format!("Memperbarui bidang SPM: \"{title}\"."),
        Some(json!({ "id": sid })),
    )
    .await;

    Ok(redirect!(index).with("status", "Capaian bidang SPM berhasil diperbarui."))
}

pub async fn toggle_sector(
    Authenticated(user): Authenticated<User>,
    mut spm_sector: SpmSector,
    request: Request,
) -> laravel::Result<Redirect> {
    if spm_sector.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let next_active = !spm_sector.is_active;
    let sid = spm_sector.id;
    let title = spm_sector.title.clone();

    update!(spm_sector {
        is_active: next_active,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "spm_sector.toggled",
        format!(
            "{} bidang SPM: \"{title}\".",
            if next_active { "Menampilkan" } else { "Menyembunyikan" }
        ),
        Some(json!({ "id": sid, "is_active": next_active })),
    )
    .await;

    Ok(redirect!(index).with("status", "Status tampilan bidang SPM diperbarui."))
}

pub async fn destroy_sector(
    Authenticated(user): Authenticated<User>,
    mut spm_sector: SpmSector,
    request: Request,
) -> laravel::Result<Redirect> {
    if spm_sector.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let sid = spm_sector.id;
    let title = spm_sector.title.clone();

    update!(spm_sector {
        is_active: false,
        deleted_at: Some(laravel::now()),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "spm_sector.deleted",
        format!("Menghapus (soft-delete) bidang SPM: \"{title}\"."),
        Some(json!({ "id": sid })),
    )
    .await;

    Ok(redirect!(index).with("status", "Bidang SPM berhasil dihapus."))
}

pub async fn store_trend(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<SpmTrendInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();
    let year = form.year.clamp(2015, 2045);
    let category_label = sanitize(&form.category_label, 60);
    let notes = form
        .notes
        .as_deref()
        .map(|s| sanitize(s, 255))
        .filter(|s| !s.is_empty());

    let created = create!(SpmTrend {
        year,
        average_index: form.average_index.clamp(0.0, 100.0),
        target_index: form.target_index.clamp(0.0, 100.0),
        category_label,
        notes,
        created_by: Some(user.id),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "spm_trend.created",
        format!("Menambahkan indeks pencapaian SPM tahun {year}."),
        Some(json!({ "id": created.id, "year": year })),
    )
    .await;

    Ok(redirect!(index).with("status", "Tren indeks SPM tahunan berhasil ditambahkan."))
}

pub async fn update_trend(
    Authenticated(user): Authenticated<User>,
    mut spm_trend: SpmTrend,
    req: ValidRequest<SpmTrendInput>,
) -> laravel::Result<Redirect> {
    if spm_trend.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let (form, request) = req.into_parts();
    let tid = spm_trend.id;
    let year = form.year.clamp(2015, 2045);
    let category_label = sanitize(&form.category_label, 60);
    let notes = form
        .notes
        .as_deref()
        .map(|s| sanitize(s, 255))
        .filter(|s| !s.is_empty());

    update!(spm_trend {
        year,
        average_index: form.average_index.clamp(0.0, 100.0),
        target_index: form.target_index.clamp(0.0, 100.0),
        category_label,
        notes,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "spm_trend.updated",
        format!("Memperbarui indeks pencapaian SPM tahun {year}."),
        Some(json!({ "id": tid, "year": year })),
    )
    .await;

    Ok(redirect!(index).with("status", "Tren indeks SPM tahunan berhasil diperbarui."))
}

pub async fn destroy_trend(
    Authenticated(user): Authenticated<User>,
    mut spm_trend: SpmTrend,
    request: Request,
) -> laravel::Result<Redirect> {
    if spm_trend.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let tid = spm_trend.id;
    let year = spm_trend.year;

    update!(spm_trend {
        deleted_at: Some(laravel::now()),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "spm_trend.deleted",
        format!("Menghapus (soft-delete) tren indeks SPM tahun {year}."),
        Some(json!({ "id": tid, "year": year })),
    )
    .await;

    Ok(redirect!(index).with("status", "Tren indeks SPM berhasil dihapus."))
}

pub async fn store_media(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<SpmMediaInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();
    let media_type = if form.media_type.trim().eq_ignore_ascii_case("video") {
        "video"
    } else {
        "photo"
    };
    let sector_code = normalize_media_sector(&form.sector_code);
    let title = sanitize(&form.title, 200);
    let caption = form
        .caption
        .as_deref()
        .map(|s| sanitize(s, 255))
        .filter(|s| !s.is_empty());

    let youtube_url = if media_type == "video" {
        let raw = form.youtube_url.as_deref().unwrap_or("").trim();
        if !raw.contains("youtube.com") && !raw.contains("youtu.be") {
            invalid!(youtube_url => "Masukkan tautan YouTube yang valid (youtube.com atau youtu.be).");
        }
        Some(raw.chars().take(300).collect::<String>())
    } else {
        None
    };

    let image_path = match form.image_file {
        Some(file) => Some(save_verified_image(file).await?),
        None => {
            if media_type == "photo" {
                invalid!(image_file => "Unggah file foto untuk galeri dokumentasi SPM.");
            }
            None
        }
    };

    let created = create!(SpmMedia {
        media_type: media_type.to_owned(),
        sector_code: sector_code.to_owned(),
        title: title.clone(),
        caption,
        youtube_url,
        image_path,
        sort_order: form.sort_order,
        is_active: form.is_active,
        created_by: Some(user.id),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "spm_media.created",
        format!("Menambahkan galeri {media_type} kegiatan SPM: \"{title}\"."),
        Some(json!({ "id": created.id, "media_type": media_type })),
    )
    .await;

    Ok(redirect!(index).with("status", "Item galeri kegiatan SPM berhasil ditambahkan."))
}

pub async fn update_media(
    Authenticated(user): Authenticated<User>,
    mut spm_media: SpmMedia,
    req: ValidRequest<SpmMediaInput>,
) -> laravel::Result<Redirect> {
    if spm_media.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let (form, request) = req.into_parts();
    let mid = spm_media.id;
    let media_type = if form.media_type.trim().eq_ignore_ascii_case("video") {
        "video"
    } else {
        "photo"
    };
    let sector_code = normalize_media_sector(&form.sector_code);
    let title = sanitize(&form.title, 200);
    let caption = form
        .caption
        .as_deref()
        .map(|s| sanitize(s, 255))
        .filter(|s| !s.is_empty());

    let youtube_url = if media_type == "video" {
        let raw = form.youtube_url.as_deref().unwrap_or("").trim();
        if !raw.contains("youtube.com") && !raw.contains("youtu.be") {
            invalid!(youtube_url => "Masukkan tautan YouTube yang valid (youtube.com atau youtu.be).");
        }
        Some(raw.chars().take(300).collect::<String>())
    } else {
        None
    };

    let image_path = match form.image_file {
        Some(file) => Some(save_verified_image(file).await?),
        None => {
            if media_type == "photo" {
                spm_media.image_path.clone()
            } else {
                None
            }
        }
    };

    update!(spm_media {
        media_type: media_type.to_owned(),
        sector_code: sector_code.to_owned(),
        title: title.clone(),
        caption,
        youtube_url,
        image_path,
        sort_order: form.sort_order,
        is_active: form.is_active,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "spm_media.updated",
        format!("Memperbarui galeri {media_type} kegiatan SPM: \"{title}\"."),
        Some(json!({ "id": mid })),
    )
    .await;

    Ok(redirect!(index).with("status", "Item galeri kegiatan SPM berhasil diperbarui."))
}

pub async fn toggle_media(
    Authenticated(user): Authenticated<User>,
    mut spm_media: SpmMedia,
    request: Request,
) -> laravel::Result<Redirect> {
    if spm_media.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let next_active = !spm_media.is_active;
    let mid = spm_media.id;
    let title = spm_media.title.clone();

    update!(spm_media {
        is_active: next_active,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "spm_media.toggled",
        format!(
            "{} media galeri SPM: \"{title}\".",
            if next_active { "Menampilkan" } else { "Menyembunyikan" }
        ),
        Some(json!({ "id": mid, "is_active": next_active })),
    )
    .await;

    Ok(redirect!(index).with("status", "Status tampilan media galeri SPM diperbarui."))
}

pub async fn destroy_media(
    Authenticated(user): Authenticated<User>,
    mut spm_media: SpmMedia,
    request: Request,
) -> laravel::Result<Redirect> {
    if spm_media.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let mid = spm_media.id;
    let title = spm_media.title.clone();

    update!(spm_media {
        is_active: false,
        deleted_at: Some(laravel::now()),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "spm_media.deleted",
        format!("Menghapus (soft-delete) media galeri SPM: \"{title}\"."),
        Some(json!({ "id": mid })),
    )
    .await;

    Ok(redirect!(index).with("status", "Media galeri SPM berhasil dihapus."))
}

async fn save_verified_image(file: UploadedFile) -> laravel::Result<String> {
    if file.size() > MAX_IMAGE_BYTES {
        invalid!(image_file => "Ukuran gambar maksimal 4 MB.");
    }

    let bytes = file.bytes().await?;
    let Some(ext) = detect_safe_image_extension(&bytes) else {
        invalid!(image_file => "Format gambar tidak valid. Gunakan JPG, PNG, atau WebP asli.");
    };

    let filename = format!("{}.{ext}", generate_random_hex());
    let dir = PathBuf::from("public").join("uploads").join("spm");
    tokio::fs::create_dir_all(&dir).await?;
    let full_path = dir.join(&filename);
    tokio::fs::write(&full_path, &bytes).await?;

    Ok(format!("/uploads/spm/{filename}"))
}

fn generate_random_hex() -> String {
    let mut rng = rand::rng();
    let bytes: [u8; 16] = rng.random();
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn detect_safe_image_extension(bytes: &[u8]) -> Option<&'static str> {
    if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
        return Some("jpg");
    }
    if bytes.len() >= 8 && bytes[..8] == [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A] {
        return Some("png");
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some("webp");
    }
    None
}

fn normalize_media_sector(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "pendidikan" => "pendidikan",
        "kesehatan" => "kesehatan",
        "pu" => "pu",
        "perumahan" => "perumahan",
        "trantibumlinmas" => "trantibumlinmas",
        "sosial" => "sosial",
        _ => "umum",
    }
}

fn normalize_code(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "pendidikan" => "pendidikan",
        "kesehatan" => "kesehatan",
        "pu" => "pu",
        "perumahan" => "perumahan",
        "trantibumlinmas" => "trantibumlinmas",
        "sosial" => "sosial",
        _ => "pendidikan",
    }
}

fn normalize_hex(raw: &str) -> String {
    let s = raw.trim();
    if s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit()) {
        s.to_ascii_uppercase()
    } else {
        "#024425".to_owned()
    }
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

fn sanitize_body(raw: &str) -> String {
    raw.replace('\0', "")
        .replace('<', "")
        .replace('>', "")
        .trim()
        .to_owned()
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
