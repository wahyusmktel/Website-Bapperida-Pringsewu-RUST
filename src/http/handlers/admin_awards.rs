use std::path::PathBuf;

use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use rand::Rng;
use serde_json::json;

use crate::models::{ActivityLog, Award, User};

const MAX_AWARD_IMAGE_BYTES: u64 = 4 * 1024 * 1024;

#[laravel::input]
#[validate(authenticated)]
pub struct AwardInput {
    #[validate(required, min_length(4), max_length(240))]
    pub name: String,
    pub year: i32,
    #[validate(required, min_length(4), max_length(40))]
    pub award_date: String,
    #[validate(required, min_length(3), max_length(100))]
    pub category: String,
    #[validate(required, min_length(3), max_length(200))]
    pub organizer: String,
    #[serde(default)]
    pub location: Option<String>,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub sort_order: i32,
    #[serde(default)]
    pub is_published: bool,
    #[validate(image, max_kilobytes(4096))]
    pub image_file: Option<UploadedFile>,
}

pub async fn index() -> laravel::Result<Page> {
    Award::seed_defaults_if_empty().await?;
    let awards = Award::query()
        .filter(Award::deleted_at.is_null())
        .order_by(Award::year.desc())
        .order_by(Award::sort_order.asc())
        .order_by(Award::created_at.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "Admin/Awards/Index",
        props! {
            awards,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<AwardInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();
    let name = sanitize(&form.name, 240);
    let slug = make_unique_slug(&name);

    let image_path = match form.image_file {
        Some(file) => Some(save_verified_award_image(file).await?),
        None => Some("/images/awards/award_ppd_pringsewu.jpg".to_owned()),
    };

    let location = form
        .location
        .as_deref()
        .map(|s| sanitize(s, 140))
        .filter(|s| !s.is_empty());

    let created = create!(Award {
        name: name.clone(),
        slug,
        year: form.year.clamp(2000, 2050),
        award_date: sanitize(&form.award_date, 40),
        category: sanitize(&form.category, 100),
        organizer: sanitize(&form.organizer, 200),
        location,
        description: sanitize(&form.description, 1500),
        image_path,
        sort_order: form.sort_order.clamp(0, 999),
        is_published: form.is_published,
        created_by: Some(user.id),
        updated_by: Some(user.id),
    })
    .await?;

    record_award_log(
        &request,
        &user,
        "award.created",
        format!("Menambahkan penghargaan \"{name}\" (Tahun {}).", form.year),
        Some(json!({ "id": created.id, "year": form.year })),
    )
    .await;

    Ok(redirect!(index).with("status", "Penghargaan berhasil ditambahkan."))
}

pub async fn update_item(
    Authenticated(user): Authenticated<User>,
    mut award: Award,
    req: ValidRequest<AwardInput>,
) -> laravel::Result<Redirect> {
    if award.deleted_at.is_some() {
        laravel::abort!(404);
    }
    let (form, request) = req.into_parts();
    let id = award.id;
    let name = sanitize(&form.name, 240);

    let image_path = match form.image_file {
        Some(file) => Some(save_verified_award_image(file).await?),
        None => award.image_path.clone(),
    };

    let location = form
        .location
        .as_deref()
        .map(|s| sanitize(s, 140))
        .filter(|s| !s.is_empty());

    update!(award {
        name: name.clone(),
        year: form.year.clamp(2000, 2050),
        award_date: sanitize(&form.award_date, 40),
        category: sanitize(&form.category, 100),
        organizer: sanitize(&form.organizer, 200),
        location,
        description: sanitize(&form.description, 1500),
        image_path,
        sort_order: form.sort_order.clamp(0, 999),
        is_published: form.is_published,
        updated_by: Some(user.id),
    })
    .await?;

    record_award_log(
        &request,
        &user,
        "award.updated",
        format!("Memperbarui penghargaan \"{name}\"."),
        Some(json!({ "id": id, "year": form.year })),
    )
    .await;

    Ok(redirect!(index).with("status", "Penghargaan berhasil diperbarui."))
}

pub async fn toggle(
    Authenticated(user): Authenticated<User>,
    mut award: Award,
    request: Request,
) -> laravel::Result<Redirect> {
    if award.deleted_at.is_some() {
        laravel::abort!(404);
    }
    let id = award.id;
    let next = !award.is_published;
    let name = award.name.clone();

    update!(award {
        is_published: next,
        updated_by: Some(user.id),
    })
    .await?;

    record_award_log(
        &request,
        &user,
        "award.toggled",
        format!(
            "{} penghargaan \"{name}\".",
            if next { "Mempublikasikan" } else { "Menyembunyikan" }
        ),
        Some(json!({ "id": id, "is_published": next })),
    )
    .await;

    Ok(redirect!(index).with("status", "Status publikasi penghargaan diperbarui."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut award: Award,
    request: Request,
) -> laravel::Result<Redirect> {
    if award.deleted_at.is_some() {
        laravel::abort!(404);
    }
    let id = award.id;
    let name = award.name.clone();

    update!(award {
        is_published: false,
        deleted_at: Some(laravel::now()),
        updated_by: Some(user.id),
    })
    .await?;

    record_award_log(
        &request,
        &user,
        "award.deleted",
        format!("Menghapus (soft-delete) penghargaan \"{name}\"."),
        Some(json!({ "id": id })),
    )
    .await;

    Ok(redirect!(index).with("status", "Penghargaan berhasil dihapus."))
}

async fn save_verified_award_image(file: UploadedFile) -> laravel::Result<String> {
    if file.size() == 0 || file.size() > MAX_AWARD_IMAGE_BYTES {
        invalid!(image_file => "Ukuran foto penghargaan maksimal 4 MB.");
    }
    let bytes = file.bytes().await?;
    let ext = if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
        "jpg"
    } else if bytes.len() >= 8 && bytes[..8] == [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A] {
        "png"
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        "webp"
    } else {
        invalid!(image_file => "Format gambar tidak valid. Gunakan JPG, PNG, atau WebP asli.");
    };

    let hex = generate_random_hex();
    let filename = format!("award_{hex}.{ext}");
    let dir = PathBuf::from("public").join("uploads").join("awards");
    tokio::fs::create_dir_all(&dir).await?;
    tokio::fs::write(dir.join(&filename), &bytes).await?;
    Ok(format!("/uploads/awards/{filename}"))
}

fn generate_random_hex() -> String {
    let mut rng = rand::rng();
    let rnd: [u8; 12] = rng.random();
    rnd.iter().map(|b| format!("{b:02x}")).collect()
}

fn make_unique_slug(name: &str) -> String {
    let base: String = name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-")
        .chars()
        .take(140)
        .collect();
    let suffix = &generate_random_hex()[..6];
    if base.is_empty() {
        format!("penghargaan-{suffix}")
    } else {
        format!("{base}-{suffix}")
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

async fn record_award_log(
    request: &Request,
    user: &User,
    action: &str,
    description: String,
    properties: Option<serde_json::Value>,
) {
    let ip = Some(request.ip().to_string());
    let ua = request.header("user-agent").map(|s| {
        let st = s.to_owned();
        if st.len() > 500 { st[..500].to_owned() } else { st }
    });
    ActivityLog::record(action, description, Some(user.id), ip, ua, properties).await;
}
