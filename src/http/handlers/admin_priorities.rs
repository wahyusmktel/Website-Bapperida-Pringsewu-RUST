use std::path::PathBuf;

use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use rand::Rng;
use serde_json::json;

use crate::models::{ActivityLog, RegionalPriority, User};

const MAX_IMAGE_BYTES: u64 = 4 * 1024 * 1024; // 4 MB

#[laravel::input]
#[validate(authenticated)]
pub struct PriorityInput {
    #[validate(required, min_length(3), max_length(20))]
    pub kind: String,
    #[validate(required, min_length(1), max_length(20))]
    pub code: String,
    #[validate(required, min_length(3), max_length(200))]
    pub title: String,
    #[validate(required, min_length(10), max_length(600))]
    pub summary: String,
    #[validate(required, min_length(10))]
    pub details: String,
    #[serde(default)]
    pub icon_key: String,
    #[serde(default)]
    pub period_label: String,
    #[serde(default)]
    pub target_outcome: Option<String>,
    #[serde(default)]
    pub lead_opd: Option<String>,
    #[serde(default)]
    pub progress_percent: i32,
    #[serde(default)]
    pub sort_order: i32,
    #[serde(default)]
    pub is_active: bool,
    #[validate(image, max_kilobytes(4096))]
    pub image_file: Option<UploadedFile>,
}

pub async fn index(_user: Authenticated<User>) -> laravel::Result<Page> {
    RegionalPriority::seed_defaults_if_empty().await?;

    let items = RegionalPriority::query()
        .filter(RegionalPriority::deleted_at.is_null())
        .order_by(RegionalPriority::kind.asc())
        .order_by(RegionalPriority::sort_order.asc())
        .get()
        .await?;

    Ok(inertia::render("Admin/Priorities/Index", props! { items }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<PriorityInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();

    let kind = if form.kind.trim().eq_ignore_ascii_case("strategi") {
        "strategi"
    } else {
        "program"
    };
    let code = sanitize(&form.code, 20).to_uppercase();
    let title = sanitize(&form.title, 200);
    let summary = sanitize(&form.summary, 600);
    let details = sanitize_body(&form.details);
    let icon_key = normalize_icon(&form.icon_key);
    let period_label = {
        let p = sanitize(&form.period_label, 60);
        if p.is_empty() {
            "RPJMD 2025–2029".to_owned()
        } else {
            p
        }
    };
    let target_outcome = clean_opt(form.target_outcome.as_deref(), 200);
    let lead_opd = clean_opt(form.lead_opd.as_deref(), 200);
    let image_path = match form.image_file {
        Some(file) => Some(save_verified_priority_image(file).await?),
        None => None,
    };

    let created = create!(RegionalPriority {
        kind: kind.to_owned(),
        code,
        title: title.clone(),
        summary,
        details,
        image_path,
        icon_key: icon_key.to_owned(),
        period_label,
        target_outcome,
        lead_opd,
        progress_percent: form.progress_percent.clamp(0, 100),
        sort_order: form.sort_order,
        is_active: form.is_active,
        created_by: Some(user.id),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "priority.created",
        format!("Menambahkan prioritas daerah ({kind}): \"{title}\"."),
        Some(json!({ "id": created.id, "kind": kind })),
    )
    .await;

    Ok(redirect!(index).with("status", "Prioritas daerah berhasil ditambahkan."))
}

pub async fn update_item(
    Authenticated(user): Authenticated<User>,
    mut priority: RegionalPriority,
    req: ValidRequest<PriorityInput>,
) -> laravel::Result<Redirect> {
    if priority.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let (form, request) = req.into_parts();
    let pid = priority.id;
    let kind = if form.kind.trim().eq_ignore_ascii_case("strategi") {
        "strategi"
    } else {
        "program"
    };
    let code = sanitize(&form.code, 20).to_uppercase();
    let title = sanitize(&form.title, 200);
    let summary = sanitize(&form.summary, 600);
    let details = sanitize_body(&form.details);
    let icon_key = normalize_icon(&form.icon_key);
    let period_label = {
        let p = sanitize(&form.period_label, 60);
        if p.is_empty() {
            "RPJMD 2025–2029".to_owned()
        } else {
            p
        }
    };
    let target_outcome = clean_opt(form.target_outcome.as_deref(), 200);
    let lead_opd = clean_opt(form.lead_opd.as_deref(), 200);
    let image_path = match form.image_file {
        Some(file) => Some(save_verified_priority_image(file).await?),
        None => priority.image_path.clone(),
    };

    update!(priority {
        kind: kind.to_owned(),
        code,
        title: title.clone(),
        summary,
        details,
        image_path,
        icon_key: icon_key.to_owned(),
        period_label,
        target_outcome,
        lead_opd,
        progress_percent: form.progress_percent.clamp(0, 100),
        sort_order: form.sort_order,
        is_active: form.is_active,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "priority.updated",
        format!("Memperbarui prioritas daerah: \"{title}\"."),
        Some(json!({ "id": pid, "kind": kind })),
    )
    .await;

    Ok(redirect!(index).with("status", "Prioritas daerah berhasil diperbarui."))
}

pub async fn toggle(
    Authenticated(user): Authenticated<User>,
    mut priority: RegionalPriority,
    request: Request,
) -> laravel::Result<Redirect> {
    if priority.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let next_active = !priority.is_active;
    let pid = priority.id;
    let title = priority.title.clone();

    update!(priority {
        is_active: next_active,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "priority.toggled",
        format!(
            "{} prioritas daerah: \"{title}\".",
            if next_active { "Mengaktifkan" } else { "Menyembunyikan" }
        ),
        Some(json!({ "id": pid, "is_active": next_active })),
    )
    .await;

    Ok(redirect!(index).with("status", "Status tampilan prioritas daerah diperbarui."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut priority: RegionalPriority,
    request: Request,
) -> laravel::Result<Redirect> {
    if priority.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let pid = priority.id;
    let title = priority.title.clone();

    update!(priority {
        is_active: false,
        deleted_at: Some(laravel::now()),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "priority.deleted",
        format!("Menghapus (soft-delete) prioritas daerah: \"{title}\"."),
        Some(json!({ "id": pid })),
    )
    .await;

    Ok(redirect!(index).with("status", "Prioritas daerah berhasil dihapus."))
}

async fn save_verified_priority_image(file: UploadedFile) -> laravel::Result<String> {
    if file.size() > MAX_IMAGE_BYTES {
        invalid!(image_file => "Ukuran gambar maksimal 4 MB.");
    }

    let bytes = file.bytes().await?;
    let Some(ext) = detect_safe_image_extension(&bytes) else {
        invalid!(image_file => "Format gambar tidak valid. Gunakan file JPG, PNG, atau WebP asli.");
    };

    let filename = format!("{}.{ext}", generate_random_hex());
    let dir = PathBuf::from("public").join("uploads").join("priorities");
    tokio::fs::create_dir_all(&dir).await?;
    let full_path = dir.join(&filename);
    tokio::fs::write(&full_path, &bytes).await?;

    Ok(format!("/uploads/priorities/{filename}"))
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

fn normalize_icon(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "graduation" => "graduation",
        "store" => "store",
        "building" => "building",
        "shield" => "shield",
        "leaf" => "leaf",
        "sparkles" => "sparkles",
        _ => "building",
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
