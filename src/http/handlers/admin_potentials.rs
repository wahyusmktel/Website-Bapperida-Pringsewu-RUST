use std::path::PathBuf;

use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use rand::Rng;
use serde_json::json;

use crate::models::{ActivityLog, GisDistrict, GisPoint, PotentialMedia, RegionalPotential, User};

const MAX_IMAGE_BYTES: u64 = 4 * 1024 * 1024;

#[laravel::input]
#[validate(authenticated)]
pub struct PotentialInput {
    #[validate(required, min_length(3), max_length(30))]
    pub sector: String,
    #[validate(required, min_length(3), max_length(200))]
    pub title: String,
    #[validate(required, min_length(2), max_length(100))]
    pub district_name: String,
    #[validate(required, min_length(10), max_length(600))]
    pub summary: String,
    #[validate(required, min_length(15))]
    pub details: String,
    #[serde(default)]
    pub metric_label: Option<String>,
    #[serde(default)]
    pub metric_value: Option<String>,
    #[serde(default)]
    pub investment_opportunity: Option<String>,
    #[serde(default)]
    pub latitude: Option<f64>,
    #[serde(default)]
    pub longitude: Option<f64>,
    #[serde(default)]
    pub sort_order: i32,
    #[serde(default)]
    pub is_active: bool,
    #[validate(image, max_kilobytes(4096))]
    pub image_file: Option<UploadedFile>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct PotentialMediaInput {
    #[validate(required, min_length(4), max_length(20))]
    pub media_type: String,
    #[serde(default)]
    pub sector: String,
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
    RegionalPotential::seed_defaults_if_empty().await?;
    GisDistrict::seed_defaults_if_empty().await?;

    let potentials = RegionalPotential::query()
        .filter(RegionalPotential::deleted_at.is_null())
        .order_by(RegionalPotential::sort_order.asc())
        .order_by(RegionalPotential::created_at.desc())
        .get()
        .await?;

    let media = PotentialMedia::query()
        .filter(PotentialMedia::deleted_at.is_null())
        .order_by(PotentialMedia::media_type.asc())
        .order_by(PotentialMedia::sort_order.asc())
        .get()
        .await?;

    let districts = GisDistrict::query()
        .filter(GisDistrict::deleted_at.is_null())
        .order_by(GisDistrict::name.asc())
        .get()
        .await?;

    // Ambil titik WebGIS berkategori 4 sektor potensi yang belum dilengkapi di modul Potensi Daerah
    let gis_points = GisPoint::query()
        .filter(GisPoint::deleted_at.is_null())
        .order_by(GisPoint::created_at.desc())
        .get()
        .await?;

    let pending_gis_points: Vec<serde_json::Value> = gis_points
        .iter()
        .filter_map(|gp| {
            let norm_sector = match gp.category.as_str() {
                "pertanian" => "pertanian",
                "perikanan" => "perikanan",
                "umkm" | "ekonomi" => "umkm",
                "pariwisata" | "wisata" => "pariwisata",
                _ => return None,
            };
            let already_exists = potentials.iter().any(|p| {
                let same_coord = match (p.latitude, p.longitude) {
                    (Some(lat), Some(lng)) => {
                        (lat - gp.latitude).abs() < 0.0005 && (lng - gp.longitude).abs() < 0.0005
                    }
                    _ => false,
                };
                let same_title = p.title.trim().eq_ignore_ascii_case(gp.name.trim());
                same_coord || same_title
            });
            if already_exists {
                return None;
            }
            Some(json!({
                "id": gp.id,
                "name": gp.name,
                "sector": norm_sector,
                "district_name": gp.district_name,
                "latitude": gp.latitude,
                "longitude": gp.longitude,
                "address": gp.address,
                "description": gp.description,
                "is_active": gp.is_active,
            }))
        })
        .collect();

    Ok(inertia::render(
        "Admin/Potentials/Index",
        props! {
            potentials,
            media,
            districts,
            pendingGisPoints => pending_gis_points,
        },
    ))
}

pub async fn store_potential(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<PotentialInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();

    let sector = normalize_sector(&form.sector);
    let title = sanitize(&form.title, 200);
    let district_name = sanitize(&form.district_name, 100);
    let summary = sanitize(&form.summary, 600);
    let details = sanitize_body(&form.details);
    let metric_label = clean_opt(form.metric_label.as_deref(), 120);
    let metric_value = clean_opt(form.metric_value.as_deref(), 120);
    let investment_opportunity = clean_opt(form.investment_opportunity.as_deref(), 255);
    let image_path = match form.image_file {
        Some(file) => Some(save_verified_image(file).await?),
        None => None,
    };

    let created = create!(RegionalPotential {
        sector: sector.to_owned(),
        title: title.clone(),
        district_name,
        summary,
        details,
        metric_label,
        metric_value,
        investment_opportunity,
        image_path,
        latitude: form.latitude,
        longitude: form.longitude,
        sort_order: form.sort_order,
        is_active: form.is_active,
        created_by: Some(user.id),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "potential.created",
        format!("Menambahkan potensi daerah: \"{title}\"."),
        Some(json!({ "id": created.id, "sector": sector })),
    )
    .await;

    Ok(redirect!(index).with("status", "Potensi daerah berhasil ditambahkan."))
}

pub async fn update_potential(
    Authenticated(user): Authenticated<User>,
    mut potential: RegionalPotential,
    req: ValidRequest<PotentialInput>,
) -> laravel::Result<Redirect> {
    if potential.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let (form, request) = req.into_parts();
    let pid = potential.id;
    let sector = normalize_sector(&form.sector);
    let title = sanitize(&form.title, 200);
    let district_name = sanitize(&form.district_name, 100);
    let summary = sanitize(&form.summary, 600);
    let details = sanitize_body(&form.details);
    let metric_label = clean_opt(form.metric_label.as_deref(), 120);
    let metric_value = clean_opt(form.metric_value.as_deref(), 120);
    let investment_opportunity = clean_opt(form.investment_opportunity.as_deref(), 255);
    let image_path = match form.image_file {
        Some(file) => Some(save_verified_image(file).await?),
        None => potential.image_path.clone(),
    };

    update!(potential {
        sector: sector.to_owned(),
        title: title.clone(),
        district_name,
        summary,
        details,
        metric_label,
        metric_value,
        investment_opportunity,
        image_path,
        latitude: form.latitude,
        longitude: form.longitude,
        sort_order: form.sort_order,
        is_active: form.is_active,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "potential.updated",
        format!("Memperbarui potensi daerah: \"{title}\"."),
        Some(json!({ "id": pid })),
    )
    .await;

    Ok(redirect!(index).with("status", "Potensi daerah berhasil diperbarui."))
}

pub async fn toggle_potential(
    Authenticated(user): Authenticated<User>,
    mut potential: RegionalPotential,
    request: Request,
) -> laravel::Result<Redirect> {
    if potential.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let next_active = !potential.is_active;
    let pid = potential.id;
    let title = potential.title.clone();

    update!(potential {
        is_active: next_active,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "potential.toggled",
        format!(
            "{} potensi daerah: \"{title}\".",
            if next_active { "Mengaktifkan" } else { "Menyembunyikan" }
        ),
        Some(json!({ "id": pid, "is_active": next_active })),
    )
    .await;

    Ok(redirect!(index).with("status", "Status potensi daerah diperbarui."))
}

pub async fn destroy_potential(
    Authenticated(user): Authenticated<User>,
    mut potential: RegionalPotential,
    request: Request,
) -> laravel::Result<Redirect> {
    if potential.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let pid = potential.id;
    let title = potential.title.clone();

    update!(potential {
        is_active: false,
        deleted_at: Some(laravel::now()),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "potential.deleted",
        format!("Menghapus (soft-delete) potensi daerah: \"{title}\"."),
        Some(json!({ "id": pid })),
    )
    .await;

    Ok(redirect!(index).with("status", "Potensi daerah berhasil dihapus."))
}

pub async fn store_media(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<PotentialMediaInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();

    let media_type = if form.media_type.trim().eq_ignore_ascii_case("video") {
        "video"
    } else {
        "photo"
    };
    let sector = normalize_sector(&form.sector);
    let title = sanitize(&form.title, 200);
    let caption = clean_opt(form.caption.as_deref(), 255);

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
                invalid!(image_file => "Unggah file foto untuk galeri foto potensi daerah.");
            }
            None
        }
    };

    let created = create!(PotentialMedia {
        media_type: media_type.to_owned(),
        sector: sector.to_owned(),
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
        "potential_media.created",
        format!("Menambahkan galeri {media_type} potensi daerah: \"{title}\"."),
        Some(json!({ "id": created.id, "media_type": media_type })),
    )
    .await;

    Ok(redirect!(index).with("status", "Item galeri potensi daerah berhasil ditambahkan."))
}

pub async fn update_media(
    Authenticated(user): Authenticated<User>,
    mut media: PotentialMedia,
    req: ValidRequest<PotentialMediaInput>,
) -> laravel::Result<Redirect> {
    if media.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let (form, request) = req.into_parts();
    let mid = media.id;

    let media_type = if form.media_type.trim().eq_ignore_ascii_case("video") {
        "video"
    } else {
        "photo"
    };
    let sector = normalize_sector(&form.sector);
    let title = sanitize(&form.title, 200);
    let caption = clean_opt(form.caption.as_deref(), 255);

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
                media.image_path.clone()
            } else {
                None
            }
        }
    };

    update!(media {
        media_type: media_type.to_owned(),
        sector: sector.to_owned(),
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
        "potential_media.updated",
        format!("Memperbarui galeri {media_type} potensi daerah: \"{title}\"."),
        Some(json!({ "id": mid, "media_type": media_type })),
    )
    .await;

    Ok(redirect!(index).with("status", "Item galeri potensi daerah berhasil diperbarui."))
}

pub async fn toggle_media(
    Authenticated(user): Authenticated<User>,
    mut media: PotentialMedia,
    request: Request,
) -> laravel::Result<Redirect> {
    if media.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let next_active = !media.is_active;
    let mid = media.id;
    let title = media.title.clone();

    update!(media {
        is_active: next_active,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "potential_media.toggled",
        format!(
            "{} media galeri potensi daerah: \"{title}\".",
            if next_active { "Mengaktifkan" } else { "Menyembunyikan" }
        ),
        Some(json!({ "id": mid, "is_active": next_active })),
    )
    .await;

    Ok(redirect!(index).with("status", "Status tampilan media galeri diperbarui."))
}

pub async fn destroy_media(
    Authenticated(user): Authenticated<User>,
    mut media: PotentialMedia,
    request: Request,
) -> laravel::Result<Redirect> {
    if media.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let mid = media.id;
    let title = media.title.clone();

    update!(media {
        is_active: false,
        deleted_at: Some(laravel::now()),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "potential_media.deleted",
        format!("Menghapus (soft-delete) media potensi daerah: \"{title}\"."),
        Some(json!({ "id": mid })),
    )
    .await;

    Ok(redirect!(index).with("status", "Media galeri berhasil dihapus."))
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
    let dir = PathBuf::from("public").join("uploads").join("potentials");
    tokio::fs::create_dir_all(&dir).await?;
    let full_path = dir.join(&filename);
    tokio::fs::write(&full_path, &bytes).await?;

    Ok(format!("/uploads/potentials/{filename}"))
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

fn normalize_sector(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "pertanian" => "pertanian",
        "perikanan" => "perikanan",
        "umkm" => "umkm",
        "pariwisata" => "pariwisata",
        _ => "pertanian",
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

fn clean_opt(raw: Option<&str>, max_len: usize) -> Option<String> {
    raw.map(|s| sanitize(s, max_len)).filter(|s| !s.is_empty())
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
