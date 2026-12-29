use std::path::PathBuf;

use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use rand::Rng;
use serde_json::json;

use crate::http::handlers::admin_users::seed_demo_musrenbang_accounts_if_missing;
use crate::http::handlers::public_musrenbang::is_musrenbang_window_open;
use crate::models::{ActivityLog, GisDistrict, MusrenbangProposal, SiteSetting, User};

const MAX_IMAGE_BYTES: u64 = 4 * 1024 * 1024;
const MAX_PDF_BYTES: u64 = 10 * 1024 * 1024;

#[laravel::input]
#[validate(authenticated)]
pub struct AdminMusrenbangCreateInput {
    pub planning_year: i32,
    #[serde(default)]
    pub stage_level: String,
    #[validate(required, min_length(2), max_length(100))]
    pub district_name: String,
    #[validate(required, min_length(2), max_length(120))]
    pub village_name: String,
    #[validate(required, min_length(3), max_length(80))]
    pub sector: String,
    #[validate(required, min_length(8), max_length(240))]
    pub title: String,
    #[serde(default)]
    pub location_detail: String,
    #[serde(default)]
    pub latitude: Option<f64>,
    #[serde(default)]
    pub longitude: Option<f64>,
    #[serde(default)]
    pub volume_unit: String,
    #[serde(default)]
    pub estimated_budget: i64,
    #[validate(required, min_length(10), max_length(12000))]
    pub description: String,
    #[serde(default)]
    pub proposer_name: String,
    #[serde(default)]
    pub proposer_role: String,
    #[serde(default)]
    pub proposer_phone: String,
    #[validate(max_kilobytes(10240))]
    pub pdf_file: Option<UploadedFile>,
    #[validate(image, max_kilobytes(4096))]
    pub photo_file: Option<UploadedFile>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct MusrenbangVerifyInput {
    #[validate(required, min_length(3), max_length(40))]
    pub status: String,
    #[serde(default)]
    pub target_opd: String,
    #[serde(default)]
    pub verifier_notes: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct MusrenbangScheduleInput {
    #[serde(default)]
    pub show_musrenbang_submission: bool,
    pub musrenbang_planning_year: i32,
    #[serde(default)]
    pub musrenbang_open_at: Option<String>,
    #[serde(default)]
    pub musrenbang_close_at: Option<String>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    MusrenbangProposal::seed_defaults_if_empty().await?;
    GisDistrict::seed_defaults_if_empty().await?;
    seed_demo_musrenbang_accounts_if_missing().await?;
    let settings = SiteSetting::current_or_seed().await?;
    let is_open = is_musrenbang_window_open(&settings);

    let all_proposals = MusrenbangProposal::query()
        .filter(MusrenbangProposal::deleted_at.is_null())
        .order_by(MusrenbangProposal::created_at.desc())
        .get()
        .await?;

    // RBAC Scoping: super_admin lihat semua; admin_kecamatan lihat kecamatannya; admin_pekon lihat pekonnya
    let proposals: Vec<MusrenbangProposal> = match user.role.as_str() {
        "super_admin" => all_proposals,
        "admin_kecamatan" => {
            let my_dist = user.district_name.as_deref().unwrap_or("").trim().to_ascii_lowercase();
            all_proposals
                .into_iter()
                .filter(|p| p.district_name.trim().to_ascii_lowercase() == my_dist)
                .collect()
        }
        "admin_pekon" => {
            let my_dist = user.district_name.as_deref().unwrap_or("").trim().to_ascii_lowercase();
            let my_vil = user
                .village_name
                .as_deref()
                .unwrap_or("")
                .trim()
                .to_ascii_lowercase();
            all_proposals
                .into_iter()
                .filter(|p| {
                    let pd = p.district_name.trim().to_ascii_lowercase();
                    let pv = p.village_name.trim().to_ascii_lowercase();
                    pd == my_dist && (pv == my_vil || pv.ends_with(&my_vil))
                })
                .collect()
        }
        _ => Vec::new(),
    };

    let districts = GisDistrict::query()
        .filter(GisDistrict::deleted_at.is_null())
        .order_by(GisDistrict::name.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "Admin/Musrenbang/Index",
        props! {
            proposals,
            districts,
            musrenbangWindow => json!({
                "is_open": is_open,
                "manual_enabled": settings.show_musrenbang_submission,
                "planning_year": settings.musrenbang_planning_year,
                "open_at": settings.musrenbang_open_at,
                "close_at": settings.musrenbang_close_at,
            }),
        },
    ))
}

pub async fn store_proposal(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<AdminMusrenbangCreateInput>,
) -> laravel::Result<Redirect> {
    let settings = SiteSetting::current_or_seed().await?;
    let is_open = is_musrenbang_window_open(&settings);

    // Hanya super_admin yang boleh input di luar jadwal; admin_pekon & admin_kecamatan wajib mengikuti jadwal RKPD
    if user.role != "super_admin" && !is_open {
        invalid!(title => "Periode pengajuan usulan E-Musrenbang RKPD saat ini sedang ditutup oleh BAPPERIDA.");
    }

    let (form, request) = req.into_parts();
    let year = if user.role == "super_admin" {
        form.planning_year.clamp(2025, 2045)
    } else {
        settings.musrenbang_planning_year.clamp(2025, 2045)
    };

    // Enforce RBAC wilayah di server (anti-spoofing!)
    let (stage_level, district_name, village_name) = match user.role.as_str() {
        "admin_pekon" => {
            let d = user.district_name.clone().unwrap_or_else(|| sanitize(&form.district_name, 100));
            let v = user.village_name.clone().unwrap_or_else(|| sanitize(&form.village_name, 120));
            ("pekon", d, v)
        }
        "admin_kecamatan" => {
            let d = user.district_name.clone().unwrap_or_else(|| sanitize(&form.district_name, 100));
            let v = sanitize(&form.village_name, 120);
            ("kecamatan", d, v)
        }
        _ => (
            normalize_stage(&form.stage_level),
            sanitize(&form.district_name, 100),
            sanitize(&form.village_name, 120),
        ),
    };

    let ticket_code = generate_ticket_code(year);
    let sector = sanitize(&form.sector, 80);
    let title = sanitize(&form.title, 240);
    let location_detail = sanitize(&form.location_detail, 220);
    let volume_unit = sanitize(&form.volume_unit, 80);
    let estimated_budget = form.estimated_budget.max(0);
    let description = sanitize_rich_html(&form.description);
    if strip_html_tags(&description).len() < 15 {
        invalid!(description => "Uraian permasalahan, urgensi & manfaat minimal 15 karakter.");
    }
    let proposer_name = {
        let s = sanitize(&form.proposer_name, 120);
        if s.is_empty() { user.name.clone() } else { s }
    };
    let proposer_role = {
        let s = sanitize(&form.proposer_role, 100);
        if s.is_empty() {
            match user.role.as_str() {
                "admin_pekon" => "Operator Pekon / Kelurahan".to_owned(),
                "admin_kecamatan" => "Admin Kecamatan".to_owned(),
                _ => "BAPPERIDA Kabupaten Pringsewu".to_owned(),
            }
        } else {
            s
        }
    };
    let proposer_phone: String = form
        .proposer_phone
        .chars()
        .filter(|c| c.is_ascii_digit())
        .take(15)
        .collect();

    // Wajib unggah berkas usulan PDF dan foto kondisi eksisting
    let proposal_pdf_path = match form.pdf_file {
        Some(file) => Some(save_verified_pdf(file).await?),
        None => invalid!(pdf_file => "Berkas usulan dalam format PDF wajib diunggah."),
    };

    let photo_path = match form.photo_file {
        Some(file) => Some(save_verified_image(file).await?),
        None => invalid!(photo_file => "Foto kondisi eksisting lokasi wajib diunggah."),
    };

    let latitude = form.latitude.filter(|v| v.is_finite() && (-90.0..=90.0).contains(v));
    let longitude = form.longitude.filter(|v| v.is_finite() && (-180.0..=180.0).contains(v));

    let initial_status = if user.role == "admin_kecamatan" {
        "verifikasi_kecamatan"
    } else {
        "diajukan"
    };

    let ip = Some(request.ip().to_string());
    let created = create!(MusrenbangProposal {
        ticket_code: ticket_code.clone(),
        planning_year: year,
        stage_level: stage_level.to_owned(),
        district_name: district_name.clone(),
        village_name: village_name.clone(),
        sector,
        title: title.clone(),
        location_detail,
        latitude,
        longitude,
        volume_unit,
        estimated_budget,
        description,
        proposer_name,
        proposer_role,
        proposer_phone,
        photo_path,
        proposal_pdf_path,
        target_opd: "Menunggu Penetapan OPD".to_owned(),
        status: initial_status,
        ip_address: ip,
        created_by: Some(user.id),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "musrenbang.created",
        format!(
            "Mengajukan usulan E-Musrenbang [{ticket_code}] ({village_name}, Kec. {district_name}): \"{title}\"."
        ),
        Some(json!({ "id": created.id, "ticket_code": ticket_code })),
    )
    .await;

    Ok(redirect!(index).with(
        "status",
        format!("Usulan berhasil diajukan dengan Nomor Tiket: {ticket_code}"),
    ))
}

pub async fn update_schedule(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<MusrenbangScheduleInput>,
) -> laravel::Result<Redirect> {
    if user.role != "super_admin" {
        laravel::abort!(403);
    }

    let (form, request) = req.into_parts();
    let mut settings = SiteSetting::current_or_seed().await?;
    let year = form.musrenbang_planning_year.clamp(2025, 2045);
    let open_at = clean_datetime(form.musrenbang_open_at.as_deref());
    let close_at = clean_datetime(form.musrenbang_close_at.as_deref());

    update!(settings {
        show_musrenbang_submission: form.show_musrenbang_submission,
        musrenbang_planning_year: year,
        musrenbang_open_at: open_at.clone(),
        musrenbang_close_at: close_at.clone(),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "musrenbang_schedule.updated",
        format!(
            "Memperbarui jadwal pengajuan E-Musrenbang RKPD {year} (Aktif: {}).",
            form.show_musrenbang_submission
        ),
        Some(json!({ "year": year, "open_at": open_at, "close_at": close_at })),
    )
    .await;

    Ok(redirect!(index).with("status", "Jadwal periode pengajuan E-Musrenbang RKPD berhasil diperbarui."))
}

pub async fn verify(
    Authenticated(user): Authenticated<User>,
    mut musrenbang_proposal: MusrenbangProposal,
    req: ValidRequest<MusrenbangVerifyInput>,
) -> laravel::Result<Redirect> {
    if musrenbang_proposal.deleted_at.is_some() {
        laravel::abort!(404);
    }

    // RBAC Check: admin_pekon tidak boleh memverifikasi; admin_kecamatan hanya kecamatannya sendiri
    if user.role == "admin_pekon" {
        laravel::abort!(403);
    }
    if user.role == "admin_kecamatan" {
        let my_dist = user.district_name.as_deref().unwrap_or("").trim().to_ascii_lowercase();
        if musrenbang_proposal.district_name.trim().to_ascii_lowercase() != my_dist {
            laravel::abort!(403);
        }
    }

    let (form, request) = req.into_parts();
    let pid = musrenbang_proposal.id;
    let ticket = musrenbang_proposal.ticket_code.clone();

    let status = if user.role == "admin_kecamatan" {
        // Admin Kecamatan hanya boleh memverifikasi di tahap kecamatan (Lolos Kecamatan / Ditangguhkan / Menunggu)
        match form.status.trim().to_ascii_lowercase().as_str() {
            "verifikasi_kecamatan" => "verifikasi_kecamatan",
            "ditangguhkan" => "ditangguhkan",
            _ => "diajukan",
        }
    } else {
        normalize_status(&form.status)
    };

    let target_opd = sanitize(&form.target_opd, 180);
    let verifier_notes = form
        .verifier_notes
        .as_deref()
        .map(|s| sanitize_body(s))
        .filter(|s| !s.is_empty());

    update!(musrenbang_proposal {
        status: status.to_owned(),
        target_opd: if target_opd.is_empty() {
            musrenbang_proposal.target_opd.clone()
        } else {
            target_opd
        },
        verifier_notes,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "musrenbang.verified",
        format!("Memperbarui status verifikasi usulan [{ticket}] menjadi \"{status}\"."),
        Some(json!({ "id": pid, "ticket_code": ticket, "status": status })),
    )
    .await;

    Ok(redirect!(index).with("status", "Status verifikasi usulan E-Musrenbang diperbarui."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut musrenbang_proposal: MusrenbangProposal,
    request: Request,
) -> laravel::Result<Redirect> {
    if musrenbang_proposal.deleted_at.is_some() {
        laravel::abort!(404);
    }

    // Superadmin boleh hapus semua; admin_pekon hanya boleh hapus usulan pekonnya jika masih berstatus "diajukan"
    if user.role == "admin_kecamatan" {
        laravel::abort!(403);
    }
    if user.role == "admin_pekon" {
        let my_vil = user.village_name.as_deref().unwrap_or("").trim().to_ascii_lowercase();
        let pv = musrenbang_proposal.village_name.trim().to_ascii_lowercase();
        if musrenbang_proposal.status != "diajukan" || (!pv.ends_with(&my_vil) && pv != my_vil) {
            laravel::abort!(403);
        }
    }

    let pid = musrenbang_proposal.id;
    let ticket = musrenbang_proposal.ticket_code.clone();

    update!(musrenbang_proposal {
        deleted_at: Some(laravel::now()),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "musrenbang.deleted",
        format!("Menghapus (soft-delete) usulan E-Musrenbang [{ticket}]."),
        Some(json!({ "id": pid, "ticket_code": ticket })),
    )
    .await;

    Ok(redirect!(index).with("status", "Usulan E-Musrenbang berhasil dihapus."))
}

fn generate_ticket_code(year: i32) -> String {
    let mut rng = rand::rng();
    let num: u32 = rng.random_range(10000..99999);
    format!("MSRB-{year}-{num}")
}

async fn save_verified_pdf(file: UploadedFile) -> laravel::Result<String> {
    if file.size() == 0 || file.size() > MAX_PDF_BYTES {
        invalid!(pdf_file => "Ukuran berkas PDF usulan tidak boleh kosong dan maksimal 10 MB.");
    }
    let bytes = file.bytes().await?;
    if bytes.len() < 5 || &bytes[0..5] != b"%PDF-" {
        invalid!(pdf_file => "File yang diunggah bukan dokumen PDF asli yang valid.");
    }
    let filename = format!("usulan_{}.pdf", generate_random_hex());
    let dir = PathBuf::from("public").join("uploads").join("musrenbang").join("pdfs");
    tokio::fs::create_dir_all(&dir).await?;
    tokio::fs::write(dir.join(&filename), &bytes).await?;
    Ok(format!("/uploads/musrenbang/pdfs/{filename}"))
}

async fn save_verified_image(file: UploadedFile) -> laravel::Result<String> {
    if file.size() > MAX_IMAGE_BYTES {
        invalid!(photo_file => "Ukuran foto kondisi eksisting maksimal 4 MB.");
    }
    let bytes = file.bytes().await?;
    let Some(ext) = detect_safe_image_extension(&bytes) else {
        invalid!(photo_file => "Format gambar tidak valid. Gunakan JPG, PNG, atau WebP asli.");
    };
    let filename = format!("{}.{ext}", generate_random_hex());
    let dir = PathBuf::from("public").join("uploads").join("musrenbang");
    tokio::fs::create_dir_all(&dir).await?;
    tokio::fs::write(dir.join(&filename), &bytes).await?;
    Ok(format!("/uploads/musrenbang/{filename}"))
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

fn clean_datetime(raw: Option<&str>) -> Option<String> {
    let s = raw?.trim();
    if s.len() >= 16 && s.as_bytes()[4] == b'-' && s.as_bytes()[10] == b'T' {
        Some(s[..16].to_owned())
    } else {
        None
    }
}

fn normalize_stage(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "pekon" => "pekon",
        "kecamatan" => "kecamatan",
        "masyarakat" => "masyarakat",
        "pokir" => "pokir",
        _ => "pekon",
    }
}

fn normalize_status(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "diajukan" => "diajukan",
        "verifikasi_kecamatan" => "verifikasi_kecamatan",
        "forum_opd" => "forum_opd",
        "diakomodir" => "diakomodir",
        "ditangguhkan" => "ditangguhkan",
        _ => "diajukan",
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

fn strip_html_tags(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut in_tag = false;
    for ch in raw.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Allowlist Rich-Text HTML Sanitizer (Anti-XSS) untuk uraian usulan E-Musrenbang
fn sanitize_rich_html(raw: &str) -> String {
    let mut cleaned = raw.replace('\0', "");
    for tag in ["script", "style", "iframe", "object", "embed"] {
        loop {
            let lower = cleaned.to_ascii_lowercase();
            let open_pat = format!("<{tag}");
            let close_pat = format!("</{tag}>");
            let Some(start) = lower.find(&open_pat) else { break };
            let end = lower[start..]
                .find(&close_pat)
                .map(|rel| start + rel + close_pat.len())
                .unwrap_or(cleaned.len());
            cleaned.replace_range(start..end, "");
        }
    }

    let mut out = String::with_capacity(cleaned.len());
    let mut chars = cleaned.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '<' {
            out.push(ch);
            continue;
        }
        let mut tag_buf = String::new();
        for tc in chars.by_ref() {
            if tc == '>' {
                break;
            }
            tag_buf.push(tc);
        }
        let trimmed = tag_buf.trim();
        if trimmed.is_empty() || trimmed.starts_with('!') || trimmed.starts_with('?') {
            continue;
        }
        let is_closing = trimmed.starts_with('/');
        let inner = trimmed.trim_start_matches('/').trim_end_matches('/').trim();
        let tag_name = inner
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();

        let allowed = matches!(
            tag_name.as_str(),
            "p" | "br"
                | "div"
                | "strong"
                | "b"
                | "em"
                | "i"
                | "u"
                | "s"
                | "strike"
                | "h2"
                | "h3"
                | "h4"
                | "ul"
                | "ol"
                | "li"
                | "blockquote"
                | "hr"
        );
        if !allowed {
            continue;
        }
        if is_closing {
            if !matches!(tag_name.as_str(), "br" | "hr") {
                out.push_str(&format!("</{tag_name}>"));
            }
        } else {
            out.push_str(&format!("<{tag_name}>"));
        }
    }
    out.trim().to_owned()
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
