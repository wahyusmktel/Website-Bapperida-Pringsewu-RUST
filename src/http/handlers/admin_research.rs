use std::path::PathBuf;

use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use rand::Rng;
use serde_json::json;

use crate::models::{ActivityLog, InnovationSubmission, ResearchItem, SiteSetting, User};

const MAX_IMAGE_BYTES: u64 = 4 * 1024 * 1024;
const MAX_PDF_BYTES: u64 = 10 * 1024 * 1024;

#[laravel::input]
#[validate(authenticated)]
pub struct ResearchItemInput {
    #[validate(required, min_length(3), max_length(40))]
    pub item_type: String,
    #[serde(default)]
    pub category: String,
    #[validate(required, min_length(3), max_length(220))]
    pub title: String,
    #[serde(default)]
    pub author_or_opd: String,
    pub year: i32,
    #[serde(default)]
    pub status_label: String,
    #[validate(required, min_length(10), max_length(2000))]
    pub summary: String,
    #[serde(default)]
    pub sort_order: i32,
    #[serde(default)]
    pub is_active: bool,
    #[validate(image, max_kilobytes(4096))]
    pub image_file: Option<UploadedFile>,
    #[validate(max_kilobytes(10240))]
    pub pdf_file: Option<UploadedFile>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SubmissionReviewInput {
    #[validate(required, min_length(3), max_length(30))]
    pub status: String,
    #[serde(default)]
    pub admin_notes: Option<String>,
}

pub async fn index(_user: Authenticated<User>) -> laravel::Result<Page> {
    ResearchItem::seed_defaults_if_empty().await?;
    let settings = SiteSetting::current_or_seed().await?;

    let items = ResearchItem::query()
        .filter(ResearchItem::deleted_at.is_null())
        .order_by(ResearchItem::sort_order.asc())
        .order_by(ResearchItem::created_at.desc())
        .get()
        .await?;

    let submissions = InnovationSubmission::query()
        .filter(InnovationSubmission::deleted_at.is_null())
        .order_by(InnovationSubmission::created_at.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "Admin/Research/Index",
        props! {
            items,
            submissions,
            showInnovationSubmission => settings.show_innovation_submission,
        },
    ))
}

pub async fn toggle_submission_feature(
    Authenticated(user): Authenticated<User>,
    request: Request,
) -> laravel::Result<Redirect> {
    let mut settings = SiteSetting::current_or_seed().await?;
    let next_val = !settings.show_innovation_submission;

    update!(settings {
        show_innovation_submission: next_val,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "innovation_submission_feature.toggled",
        format!(
            "{} fitur Pengajuan Riset & Inovasi Publik (Lomba Inovasi).",
            if next_val { "Mengaktifkan" } else { "Menonaktifkan" }
        ),
        Some(json!({ "show_innovation_submission": next_val })),
    )
    .await;

    Ok(redirect!(index).with(
        "status",
        if next_val {
            "Fitur pengajuan riset & inovasi masyarakat diaktifkan."
        } else {
            "Fitur pengajuan riset & inovasi masyarakat dinonaktifkan."
        },
    ))
}

pub async fn store_item(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<ResearchItemInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();
    let item_type = normalize_item_type(&form.item_type);
    let category = sanitize(&form.category, 100);
    let title = sanitize(&form.title, 220);
    let author_or_opd = sanitize(&form.author_or_opd, 180);
    let status_label = sanitize(&form.status_label, 50);
    let summary = sanitize_body(&form.summary);

    let image_path = match form.image_file {
        Some(file) => Some(save_verified_image(file).await?),
        None => None,
    };
    let pdf_path = match form.pdf_file {
        Some(file) => Some(save_verified_pdf(file).await?),
        None => None,
    };

    let created = create!(ResearchItem {
        item_type: item_type.to_owned(),
        category: if category.is_empty() {
            "Umum".to_owned()
        } else {
            category
        },
        title: title.clone(),
        author_or_opd,
        year: form.year.clamp(2015, 2045),
        status_label: if status_label.is_empty() {
            "Terpublikasi".to_owned()
        } else {
            status_label
        },
        summary,
        image_path,
        pdf_path,
        download_count: 0,
        sort_order: form.sort_order,
        is_active: form.is_active,
        created_by: Some(user.id),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "research_item.created",
        format!("Menambahkan konten RIDA ({item_type}): \"{title}\"."),
        Some(json!({ "id": created.id, "item_type": item_type })),
    )
    .await;

    Ok(redirect!(index).with("status", "Konten Riset & Inovasi berhasil ditambahkan."))
}

pub async fn update_item(
    Authenticated(user): Authenticated<User>,
    mut research_item: ResearchItem,
    req: ValidRequest<ResearchItemInput>,
) -> laravel::Result<Redirect> {
    if research_item.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let (form, request) = req.into_parts();
    let rid = research_item.id;
    let item_type = normalize_item_type(&form.item_type);
    let category = sanitize(&form.category, 100);
    let title = sanitize(&form.title, 220);
    let author_or_opd = sanitize(&form.author_or_opd, 180);
    let status_label = sanitize(&form.status_label, 50);
    let summary = sanitize_body(&form.summary);

    let image_path = match form.image_file {
        Some(file) => Some(save_verified_image(file).await?),
        None => research_item.image_path.clone(),
    };
    let pdf_path = match form.pdf_file {
        Some(file) => Some(save_verified_pdf(file).await?),
        None => research_item.pdf_path.clone(),
    };

    update!(research_item {
        item_type: item_type.to_owned(),
        category: if category.is_empty() {
            "Umum".to_owned()
        } else {
            category
        },
        title: title.clone(),
        author_or_opd,
        year: form.year.clamp(2015, 2045),
        status_label: if status_label.is_empty() {
            "Terpublikasi".to_owned()
        } else {
            status_label
        },
        summary,
        image_path,
        pdf_path,
        sort_order: form.sort_order,
        is_active: form.is_active,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "research_item.updated",
        format!("Memperbarui konten RIDA: \"{title}\"."),
        Some(json!({ "id": rid })),
    )
    .await;

    Ok(redirect!(index).with("status", "Konten Riset & Inovasi berhasil diperbarui."))
}

pub async fn toggle_item(
    Authenticated(user): Authenticated<User>,
    mut research_item: ResearchItem,
    request: Request,
) -> laravel::Result<Redirect> {
    if research_item.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let next_active = !research_item.is_active;
    let rid = research_item.id;
    let title = research_item.title.clone();

    update!(research_item {
        is_active: next_active,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "research_item.toggled",
        format!(
            "{} konten RIDA: \"{title}\".",
            if next_active { "Menampilkan" } else { "Menyembunyikan" }
        ),
        Some(json!({ "id": rid, "is_active": next_active })),
    )
    .await;

    Ok(redirect!(index).with("status", "Status tampilan konten RIDA diperbarui."))
}

pub async fn destroy_item(
    Authenticated(user): Authenticated<User>,
    mut research_item: ResearchItem,
    request: Request,
) -> laravel::Result<Redirect> {
    if research_item.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let rid = research_item.id;
    let title = research_item.title.clone();

    update!(research_item {
        is_active: false,
        deleted_at: Some(laravel::now()),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "research_item.deleted",
        format!("Menghapus (soft-delete) konten RIDA: \"{title}\"."),
        Some(json!({ "id": rid })),
    )
    .await;

    Ok(redirect!(index).with("status", "Konten RIDA berhasil dihapus."))
}

pub async fn review_submission(
    Authenticated(user): Authenticated<User>,
    mut innovation_submission: InnovationSubmission,
    req: ValidRequest<SubmissionReviewInput>,
) -> laravel::Result<Redirect> {
    if innovation_submission.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let (form, request) = req.into_parts();
    let sid = innovation_submission.id;
    let title = innovation_submission.title.clone();
    let status = normalize_submission_status(&form.status);
    let admin_notes = form
        .admin_notes
        .as_deref()
        .map(|s| sanitize_body(s))
        .filter(|s| !s.is_empty());

    update!(innovation_submission {
        status: status.to_owned(),
        admin_notes,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "innovation_submission.reviewed",
        format!("Memperbarui status pengajuan inovasi \"{title}\" menjadi {status}."),
        Some(json!({ "id": sid, "status": status })),
    )
    .await;

    Ok(redirect!(index).with("status", "Status pengajuan inovasi berhasil diperbarui."))
}

pub async fn destroy_submission(
    Authenticated(user): Authenticated<User>,
    mut innovation_submission: InnovationSubmission,
    request: Request,
) -> laravel::Result<Redirect> {
    if innovation_submission.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let sid = innovation_submission.id;
    let title = innovation_submission.title.clone();

    update!(innovation_submission {
        deleted_at: Some(laravel::now()),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "innovation_submission.deleted",
        format!("Menghapus (soft-delete) pengajuan inovasi: \"{title}\"."),
        Some(json!({ "id": sid })),
    )
    .await;

    Ok(redirect!(index).with("status", "Pengajuan inovasi berhasil dihapus."))
}

async fn save_verified_image(file: UploadedFile) -> laravel::Result<String> {
    if file.size() > MAX_IMAGE_BYTES {
        invalid!(image_file => "Ukuran gambar sampul maksimal 4 MB.");
    }
    let bytes = file.bytes().await?;
    let Some(ext) = detect_safe_image_extension(&bytes) else {
        invalid!(image_file => "Format gambar tidak valid. Gunakan JPG, PNG, atau WebP asli.");
    };
    let filename = format!("{}.{ext}", generate_random_hex());
    let dir = PathBuf::from("public").join("uploads").join("research").join("images");
    tokio::fs::create_dir_all(&dir).await?;
    tokio::fs::write(dir.join(&filename), &bytes).await?;
    Ok(format!("/uploads/research/images/{filename}"))
}

async fn save_verified_pdf(file: UploadedFile) -> laravel::Result<String> {
    if file.size() > MAX_PDF_BYTES {
        invalid!(pdf_file => "Ukuran file PDF maksimal 10 MB.");
    }
    let bytes = file.bytes().await?;
    if bytes.len() < 5 || &bytes[0..5] != b"%PDF-" {
        invalid!(pdf_file => "File yang diunggah bukan dokumen PDF asli yang valid.");
    }
    let filename = format!("{}.pdf", generate_random_hex());
    let dir = PathBuf::from("public").join("uploads").join("research").join("pdfs");
    tokio::fs::create_dir_all(&dir).await?;
    tokio::fs::write(dir.join(&filename), &bytes).await?;
    Ok(format!("/uploads/research/pdfs/{filename}"))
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

fn normalize_item_type(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "hasil_penelitian" => "hasil_penelitian",
        "layanan_inovasi" => "layanan_inovasi",
        "hibah_kompetisi" => "hibah_kompetisi",
        "laporan_riset" => "laporan_riset",
        _ => "hasil_penelitian",
    }
}

fn normalize_submission_status(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "pending" => "pending",
        "reviewed" => "reviewed",
        "shortlisted" => "shortlisted",
        "approved" => "approved",
        "rejected" => "rejected",
        _ => "pending",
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
