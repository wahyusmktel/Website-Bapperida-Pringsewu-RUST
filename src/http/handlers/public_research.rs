use std::path::PathBuf;

use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use rand::Rng;
use serde_json::json;

use crate::models::{ActivityLog, InnovationSubmission, ResearchItem, SiteSetting};
use crate::services::security;

const MAX_PDF_BYTES: u64 = 10 * 1024 * 1024;

#[laravel::input]
#[validate(anyone)]
pub struct PublicInnovationSubmissionInput {
    #[validate(required, min_length(3), max_length(150))]
    pub applicant_name: String,
    #[validate(required, min_length(2), max_length(40))]
    pub applicant_type: String,
    #[serde(default)]
    pub institution: String,
    #[validate(required, email, max_length(150))]
    pub email: String,
    #[validate(required, min_length(8), max_length(30))]
    pub phone: String,
    #[validate(required, min_length(3), max_length(40))]
    pub submission_type: String,
    #[validate(required, min_length(5), max_length(220))]
    pub title: String,
    #[serde(default)]
    pub sector: String,
    #[validate(required, min_length(20), max_length(3000))]
    pub summary: String,
    /// Honeypot anti-bot field (harus selalu kosong)
    #[serde(default)]
    pub website_hp: String,
    #[validate(max_kilobytes(10240))]
    pub proposal_pdf: Option<UploadedFile>,
}

pub async fn index() -> laravel::Result<Page> {
    ResearchItem::seed_defaults_if_empty().await?;
    let settings = SiteSetting::current_or_seed().await?;

    let items = ResearchItem::query()
        .filter(ResearchItem::deleted_at.is_null() & ResearchItem::is_active.eq(true))
        .order_by(ResearchItem::sort_order.asc())
        .order_by(ResearchItem::year.desc())
        .get()
        .await?;

    let approved_submissions_count = InnovationSubmission::query()
        .filter(
            InnovationSubmission::deleted_at.is_null()
                & InnovationSubmission::status.ne("rejected"),
        )
        .count()
        .await?;

    Ok(inertia::render(
        "Public/RisetInovasi",
        props! {
            items,
            showInnovationSubmission => settings.show_innovation_submission,
            submissionsCount => approved_submissions_count,
        },
    ))
}

pub async fn submit_innovation(
    req: ValidRequest<PublicInnovationSubmissionInput>,
) -> laravel::Result<Redirect> {
    let settings = SiteSetting::current_or_seed().await?;
    if !settings.show_innovation_submission {
        invalid!(title => "Periode pengajuan riset & inovasi daerah saat ini sedang ditutup oleh administrator.");
    }

    let (form, request) = req.into_parts();

    // Anti-bot honeypot: diam-diam tolak jika terisi
    if !form.website_hp.trim().is_empty() {
        return Ok(redirect!(index).with(
            "status",
            "Terima kasih, usulan riset & inovasi Anda telah diterima.",
        ));
    }

    // Active WAF Payload Inspection (XSS / Script / SQLi / SSTI Blocking)
    for val in [
        form.applicant_name.as_str(),
        form.institution.as_str(),
        form.email.as_str(),
        form.phone.as_str(),
        form.title.as_str(),
        form.sector.as_str(),
        form.summary.as_str(),
    ] {
        if let Some(attack) = security::detect_malicious_payload(val) {
            security::record_blocked_attack(&request, "pengajuan_riset_inovasi", attack, val).await;
            invalid!(title => "Pengajuan ditolak oleh sistem keamanan karena mengandung kode skrip atau karakter berbahaya.");
        }
    }

    let applicant_name = security::strict_sanitize_plain(&form.applicant_name, 150);
    let applicant_type = normalize_applicant_type(&form.applicant_type);
    let institution = security::strict_sanitize_plain(&form.institution, 180);
    let email = security::strict_sanitize_plain(&form.email, 150).to_ascii_lowercase();
    let phone = security::strict_sanitize_plain(&form.phone, 30);
    let submission_type = normalize_submission_type(&form.submission_type);
    let title = security::strict_sanitize_plain(&form.title, 220);
    let sector = security::strict_sanitize_plain(&form.sector, 100);
    let summary = security::strict_sanitize_multiline(&form.summary, 4000);

    let proposal_pdf_path = match form.proposal_pdf {
        Some(file) => Some(save_verified_pdf(file).await?),
        None => None,
    };

    let ip = Some(request.ip().to_string());
    let created = create!(InnovationSubmission {
        applicant_name: applicant_name.clone(),
        applicant_type: applicant_type.to_owned(),
        institution,
        email,
        phone,
        submission_type: submission_type.to_owned(),
        title: title.clone(),
        sector: if sector.is_empty() {
            "Pelayanan Publik".to_owned()
        } else {
            sector
        },
        summary,
        proposal_pdf_path,
        status: "pending",
        ip_address: ip.clone(),
    })
    .await?;

    let user_agent = request.header("user-agent").map(|ua| {
        let s = ua.to_owned();
        if s.len() > 500 { s[..500].to_owned() } else { s }
    });
    ActivityLog::record(
        "innovation_submission.created",
        format!("Pengajuan inovasi/riset publik baru oleh {applicant_name}: \"{title}\"."),
        None,
        ip,
        user_agent,
        Some(json!({ "id": created.id, "submission_type": submission_type })),
    )
    .await;

    Ok(redirect!(index).with(
        "status",
        "Terima kasih! Usulan riset & inovasi Anda berhasil dikirim dan menunggu verifikasi Tim RIDA BAPPERIDA.",
    ))
}

async fn save_verified_pdf(file: UploadedFile) -> laravel::Result<String> {
    if file.size() > MAX_PDF_BYTES {
        invalid!(proposal_pdf => "Ukuran file proposal PDF maksimal 10 MB.");
    }
    let bytes = file.bytes().await?;
    if bytes.len() < 5 || &bytes[0..5] != b"%PDF-" {
        invalid!(proposal_pdf => "File yang diunggah bukan dokumen PDF asli yang valid.");
    }

    let filename = format!("{}.pdf", generate_random_hex());
    let dir = PathBuf::from("public")
        .join("uploads")
        .join("research")
        .join("proposals");
    tokio::fs::create_dir_all(&dir).await?;
    tokio::fs::write(dir.join(&filename), &bytes).await?;

    Ok(format!("/uploads/research/proposals/{filename}"))
}

fn generate_random_hex() -> String {
    let mut rng = rand::rng();
    let bytes: [u8; 16] = rng.random();
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn normalize_applicant_type(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "masyarakat" => "masyarakat",
        "opd" => "opd",
        "pekon" => "pekon",
        "pelajar_mahasiswa" => "pelajar_mahasiswa",
        "umkm" => "umkm",
        _ => "masyarakat",
    }
}

fn normalize_submission_type(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "inovasi_daerah" => "inovasi_daerah",
        "kompetisi_inovasi" => "kompetisi_inovasi",
        "usulan_riset" => "usulan_riset",
        _ => "inovasi_daerah",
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
