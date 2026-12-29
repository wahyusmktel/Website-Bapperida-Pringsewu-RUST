use std::path::PathBuf;

use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use rand::Rng;
use serde_json::json;

use crate::models::{ActivityLog, RegionalDocument, User};

const MAX_DOC_PDF_BYTES: u64 = 25 * 1024 * 1024;

#[laravel::input]
#[validate(authenticated)]
pub struct RegionalDocumentInput {
    #[validate(required, min_length(3), max_length(40))]
    pub category_slug: String,
    #[validate(required, min_length(2), max_length(40))]
    pub doc_type: String,
    #[validate(required, min_length(5), max_length(240))]
    pub title: String,
    pub year: i32,
    #[validate(required, min_length(2), max_length(120))]
    pub document_number: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub file_size_label: String,
    #[serde(default)]
    pub external_url: Option<String>,
    #[serde(default)]
    pub is_published: bool,
    #[validate(max_kilobytes(25600))]
    pub pdf_file: Option<UploadedFile>,
}

pub async fn index() -> laravel::Result<Page> {
    RegionalDocument::seed_defaults_if_empty().await?;
    let documents = RegionalDocument::query()
        .filter(RegionalDocument::deleted_at.is_null())
        .order_by(RegionalDocument::year.desc())
        .order_by(RegionalDocument::created_at.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "Admin/Documents/Index",
        props! {
            documents,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<RegionalDocumentInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();
    let title = sanitize(&form.title, 240);
    let cat = normalize_doc_category(&form.category_slug);
    let slug = make_unique_slug(&title);

    let ext_url = form
        .external_url
        .as_deref()
        .map(str::trim)
        .filter(|s| s.starts_with("https://") || s.starts_with("http://"))
        .map(|s| s.chars().take(500).collect::<String>());

    let (file_path, size_label) = match form.pdf_file {
        Some(file) => {
            let sz = format_size_bytes(file.size());
            let path = save_verified_doc_pdf(file).await?;
            (Some(path), sz)
        }
        None => {
            let s = sanitize(&form.file_size_label, 30);
            let default_lbl = if ext_url.is_some() {
                "Google Drive PDF".to_owned()
            } else {
                "PDF".to_owned()
            };
            (ext_url, if s.is_empty() { default_lbl } else { s })
        }
    };

    let created = create!(RegionalDocument {
        category_slug: cat.to_owned(),
        doc_type: sanitize(&form.doc_type, 40),
        title: title.clone(),
        slug,
        year: form.year.clamp(2000, 2050),
        document_number: sanitize(&form.document_number, 120),
        description: sanitize(&form.description, 1500),
        file_path,
        file_size_label: size_label,
        downloads_count: 0,
        is_published: form.is_published,
        created_by: Some(user.id),
        updated_by: Some(user.id),
    })
    .await?;

    record_doc_log(
        &request,
        &user,
        "regional_document.created",
        format!("Menambahkan dokumen daerah \"{title}\" ({cat})."),
        Some(json!({ "id": created.id, "category": cat })),
    )
    .await;

    Ok(redirect!(index).with("status", "Dokumen daerah berhasil ditambahkan."))
}

pub async fn update_item(
    Authenticated(user): Authenticated<User>,
    mut regional_document: RegionalDocument,
    req: ValidRequest<RegionalDocumentInput>,
) -> laravel::Result<Redirect> {
    if regional_document.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let (form, request) = req.into_parts();
    let id = regional_document.id;
    let title = sanitize(&form.title, 240);
    let cat = normalize_doc_category(&form.category_slug);

    let ext_url = form
        .external_url
        .as_deref()
        .map(str::trim)
        .filter(|s| s.starts_with("https://") || s.starts_with("http://"))
        .map(|s| s.chars().take(500).collect::<String>());

    let (file_path, size_label) = match form.pdf_file {
        Some(file) => {
            let sz = format_size_bytes(file.size());
            let path = save_verified_doc_pdf(file).await?;
            (Some(path), sz)
        }
        None => {
            let s = sanitize(&form.file_size_label, 30);
            let next_path = ext_url.or_else(|| regional_document.file_path.clone());
            (
                next_path,
                if s.is_empty() {
                    regional_document.file_size_label.clone()
                } else {
                    s
                },
            )
        }
    };

    update!(regional_document {
        category_slug: cat.to_owned(),
        doc_type: sanitize(&form.doc_type, 40),
        title: title.clone(),
        year: form.year.clamp(2000, 2050),
        document_number: sanitize(&form.document_number, 120),
        description: sanitize(&form.description, 1500),
        file_path,
        file_size_label: size_label,
        is_published: form.is_published,
        updated_by: Some(user.id),
    })
    .await?;

    record_doc_log(
        &request,
        &user,
        "regional_document.updated",
        format!("Memperbarui dokumen daerah \"{title}\"."),
        Some(json!({ "id": id, "category": cat })),
    )
    .await;

    Ok(redirect!(index).with("status", "Dokumen daerah berhasil diperbarui."))
}

pub async fn toggle(
    Authenticated(user): Authenticated<User>,
    mut regional_document: RegionalDocument,
    request: Request,
) -> laravel::Result<Redirect> {
    if regional_document.deleted_at.is_some() {
        laravel::abort!(404);
    }
    let id = regional_document.id;
    let next = !regional_document.is_published;
    let title = regional_document.title.clone();

    update!(regional_document {
        is_published: next,
        updated_by: Some(user.id),
    })
    .await?;

    record_doc_log(
        &request,
        &user,
        "regional_document.toggled",
        format!(
            "{} dokumen daerah \"{title}\".",
            if next { "Mempublikasikan" } else { "Menyembunyikan" }
        ),
        Some(json!({ "id": id, "is_published": next })),
    )
    .await;

    Ok(redirect!(index).with("status", "Status publikasi dokumen diperbarui."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut regional_document: RegionalDocument,
    request: Request,
) -> laravel::Result<Redirect> {
    if regional_document.deleted_at.is_some() {
        laravel::abort!(404);
    }
    let id = regional_document.id;
    let title = regional_document.title.clone();

    update!(regional_document {
        is_published: false,
        deleted_at: Some(laravel::now()),
        updated_by: Some(user.id),
    })
    .await?;

    record_doc_log(
        &request,
        &user,
        "regional_document.deleted",
        format!("Menghapus (soft-delete) dokumen daerah \"{title}\"."),
        Some(json!({ "id": id })),
    )
    .await;

    Ok(redirect!(index).with("status", "Dokumen daerah berhasil dihapus."))
}

async fn save_verified_doc_pdf(file: UploadedFile) -> laravel::Result<String> {
    if file.size() == 0 || file.size() > MAX_DOC_PDF_BYTES {
        invalid!(pdf_file => "Ukuran file PDF maksimal 25 MB.");
    }
    let bytes = file.bytes().await?;
    if bytes.len() < 5 || &bytes[0..5] != b"%PDF-" {
        invalid!(pdf_file => "File yang diunggah bukan berkas PDF asli yang valid.");
    }
    let hex = generate_random_hex();
    let filename = format!("dokumen_{hex}.pdf");
    let dir = PathBuf::from("public").join("uploads").join("documents");
    tokio::fs::create_dir_all(&dir).await?;
    tokio::fs::write(dir.join(&filename), &bytes).await?;
    Ok(format!("/uploads/documents/{filename}"))
}

fn generate_random_hex() -> String {
    let mut rng = rand::rng();
    let rnd: [u8; 12] = rng.random();
    rnd.iter().map(|b| format!("{b:02x}")).collect()
}

fn format_size_bytes(size: u64) -> String {
    if size >= 1024 * 1024 {
        format!("{:.1} MB", size as f64 / (1024.0 * 1024.0))
    } else if size >= 1024 {
        format!("{} KB", size / 1024)
    } else {
        format!("{size} B")
    }
}

fn make_unique_slug(title: &str) -> String {
    let base: String = title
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
        format!("dokumen-{suffix}")
    } else {
        format!("{base}-{suffix}")
    }
}

fn normalize_doc_category(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "kajian" => "kajian",
        "analisis" => "analisis",
        "laporan-iid" => "laporan-iid",
        "laporan-idsd" => "laporan-idsd",
        "laporan-ipkd" => "laporan-ipkd",
        "laporan-lakip" => "laporan-lakip",
        _ => "perencanaan",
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

async fn record_doc_log(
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
