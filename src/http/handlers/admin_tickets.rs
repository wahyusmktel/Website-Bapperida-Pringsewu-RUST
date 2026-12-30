use std::collections::HashMap;
use std::path::PathBuf;

use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use rand::Rng;
use serde_json::json;

use crate::models::{ActivityLog, SupportTicket, SupportTicketMessage, User};
use crate::services::security;

const MAX_ATTACHMENT_BYTES: u64 = 8 * 1024 * 1024; // 8 MB

#[laravel::input]
#[validate(authenticated)]
pub struct CreateTicketInput {
    #[validate(required, min_length(4), max_length(180))]
    pub subject: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub priority: String,
    #[validate(required, min_length(3), max_length(40))]
    pub target_role: String,
    #[serde(default)]
    pub target_district: String,
    #[serde(default)]
    pub target_village: String,
    #[validate(required, min_length(4), max_length(12000))]
    pub message: String,
    pub attachment_file: Option<UploadedFile>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ReplyTicketInput {
    #[validate(required, min_length(1), max_length(12000))]
    pub body: String,
    pub attachment_file: Option<UploadedFile>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateTicketStatusInput {
    #[validate(required, min_length(3), max_length(30))]
    pub status: String,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let all_tickets = SupportTicket::query()
        .filter(SupportTicket::deleted_at.is_null())
        .order_by(SupportTicket::updated_at.desc())
        .get()
        .await?;

    let visible: Vec<SupportTicket> = all_tickets
        .into_iter()
        .filter(|t| can_access_ticket(&user, t))
        .collect();

    let all_messages = SupportTicketMessage::query()
        .filter(SupportTicketMessage::deleted_at.is_null())
        .order_by(SupportTicketMessage::created_at.asc())
        .get()
        .await?;

    let mut msg_map: HashMap<String, Vec<serde_json::Value>> = HashMap::new();
    for m in all_messages {
        msg_map
            .entry(m.ticket_id.to_string())
            .or_default()
            .push(json!({
                "id": m.id,
                "sender_user_id": m.sender_user_id,
                "sender_name": m.sender_name,
                "sender_role": m.sender_role,
                "body": m.body,
                "attachment_path": m.attachment_path,
                "attachment_name": m.attachment_name,
                "created_at": m.created_at,
            }));
    }

    let items: Vec<serde_json::Value> = visible
        .iter()
        .map(|t| {
            let tid = t.id.to_string();
            let messages = msg_map.remove(&tid).unwrap_or_default();
            json!({
                "id": t.id,
                "ticket_code": t.ticket_code,
                "subject": t.subject,
                "category": t.category,
                "priority": t.priority,
                "status": t.status,
                "sender_user_id": t.sender_user_id,
                "sender_name": t.sender_name,
                "sender_role": t.sender_role,
                "sender_district": t.sender_district,
                "sender_village": t.sender_village,
                "target_role": t.target_role,
                "target_district": t.target_district,
                "target_village": t.target_village,
                "created_at": t.created_at,
                "updated_at": t.updated_at,
                "messages": messages,
            })
        })
        .collect();

    let stats = json!({
        "total": visible.len(),
        "open": visible.iter().filter(|t| t.status == "open").count(),
        "in_progress": visible.iter().filter(|t| t.status == "in_progress").count(),
        "resolved": visible.iter().filter(|t| t.status == "resolved" || t.status == "closed").count(),
    });

    Ok(inertia::render(
        "Admin/Tickets/Index",
        props! {
            tickets => items,
            stats,
            currentUser => json!({
                "id": user.id,
                "name": user.name,
                "role": user.role,
                "district_name": user.district_name,
                "village_name": user.village_name,
            }),
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<CreateTicketInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();

    for val in [
        form.subject.as_str(),
        form.category.as_str(),
        form.target_district.as_str(),
        form.target_village.as_str(),
    ] {
        if let Some(attack) = security::detect_malicious_payload(val) {
            security::record_blocked_attack(&request, "support_ticket_create", attack, val).await;
            invalid!(subject => "Ticket ditolak oleh Active WAF karena mengandung pola skrip berbahaya.");
        }
    }

    if let Some(attack) = detect_rich_html_attack(&form.message) {
        security::record_blocked_attack(&request, "support_ticket_body", attack, &form.message)
            .await;
        invalid!(message => "Isi pesan ditolak oleh Active WAF karena mengandung skrip berbahaya.");
    }

    let (attachment_path, attachment_name) = match form.attachment_file {
        Some(file) if file.size() > 0 => match save_safe_ticket_attachment(file).await {
            Ok((path, name)) => (Some(path), Some(name)),
            Err(msg) => invalid!(attachment_file => msg),
        },
        _ => (None, None),
    };

    let subject = security::strict_sanitize_plain(&form.subject, 180);
    let body = sanitize_safe_rich_html(&form.message);
    let category = match form.category.trim() {
        "SPPG MBG" => "SPPG MBG",
        "E-Musrenbang" => "E-Musrenbang",
        "Akun & Akses" => "Akun & Akses",
        "Teknis Sistem" => "Teknis Sistem",
        _ => "Koordinasi Umum",
    };
    let priority = match form.priority.trim().to_ascii_lowercase().as_str() {
        "urgent" => "urgent",
        "high" => "high",
        _ => "normal",
    };
    let target_role = match form.target_role.trim() {
        "super_admin" => "super_admin",
        "admin_kecamatan" => "admin_kecamatan",
        "admin_pekon" => "admin_pekon",
        "pengelola_sppg" => "pengelola_sppg",
        _ => "super_admin",
    };

    let target_district = if target_role == "super_admin" {
        None
    } else if !form.target_district.trim().is_empty() {
        Some(security::strict_sanitize_plain(&form.target_district, 100))
    } else {
        user.district_name.clone()
    };

    let target_village = if matches!(target_role, "admin_pekon" | "pengelola_sppg")
        && !form.target_village.trim().is_empty()
    {
        Some(security::strict_sanitize_plain(&form.target_village, 120))
    } else {
        None
    };

    let today: String = laravel::now()
        .to_string()
        .chars()
        .take(10)
        .collect::<String>()
        .replace('-', "");
    let suffix: u16 = {
        let mut rng = rand::rng();
        rng.random_range(1000..9999)
    };
    let ticket_code = format!("TKT-{today}-{suffix}");

    let created = create!(SupportTicket {
        ticket_code: ticket_code.clone(),
        subject: subject.clone(),
        category: category.to_owned(),
        priority: priority.to_owned(),
        status: "open".to_owned(),
        sender_user_id: user.id,
        sender_name: user.name.clone(),
        sender_role: user.role.clone(),
        sender_district: user.district_name.clone(),
        sender_village: user.village_name.clone(),
        target_role: target_role.to_owned(),
        target_district,
        target_village,
        target_user_id: None,
        created_by: Some(user.id),
        updated_by: Some(user.id),
    })
    .await?;

    let _ = create!(SupportTicketMessage {
        ticket_id: created.id,
        sender_user_id: user.id,
        sender_name: user.name.clone(),
        sender_role: user.role.clone(),
        body,
        attachment_path,
        attachment_name,
        created_by: Some(user.id),
        updated_by: Some(user.id),
    })
    .await?;

    let ip = Some(request.ip().to_string());
    let ua = request.header("user-agent").map(|s| s.chars().take(500).collect());
    ActivityLog::record(
        "ticket.created",
        format!("Membuat Ticket {ticket_code} (\"{subject}\") ke role {target_role}."),
        Some(user.id),
        ip,
        ua,
        Some(json!({ "id": created.id, "ticket_code": ticket_code, "target_role": target_role })),
    )
    .await;

    Ok(redirect!(index).with("status", format!("Ticket {ticket_code} berhasil dikirim.")))
}

pub async fn reply(
    Authenticated(user): Authenticated<User>,
    mut support_ticket: SupportTicket,
    req: ValidRequest<ReplyTicketInput>,
) -> laravel::Result<Redirect> {
    if support_ticket.deleted_at.is_some() {
        laravel::abort!(404);
    }
    if !can_access_ticket(&user, &support_ticket) {
        laravel::abort!(403);
    }

    let (form, request) = req.into_parts();
    if let Some(attack) = detect_rich_html_attack(&form.body) {
        security::record_blocked_attack(&request, "support_ticket_reply", attack, &form.body).await;
        invalid!(body => "Balasan ditolak oleh Active WAF karena mengandung skrip berbahaya.");
    }

    let (attachment_path, attachment_name) = match form.attachment_file {
        Some(file) if file.size() > 0 => match save_safe_ticket_attachment(file).await {
            Ok((path, name)) => (Some(path), Some(name)),
            Err(msg) => invalid!(attachment_file => msg),
        },
        _ => (None, None),
    };

    let clean_body = sanitize_safe_rich_html(&form.body);
    let tid = support_ticket.id;

    let _ = create!(SupportTicketMessage {
        ticket_id: tid,
        sender_user_id: user.id,
        sender_name: user.name.clone(),
        sender_role: user.role.clone(),
        body: clean_body,
        attachment_path,
        attachment_name,
        created_by: Some(user.id),
        updated_by: Some(user.id),
    })
    .await?;

    let next_status = if support_ticket.status == "open" && support_ticket.sender_user_id != user.id
    {
        "in_progress".to_owned()
    } else {
        support_ticket.status.clone()
    };

    update!(support_ticket {
        status: next_status,
        updated_by: Some(user.id),
    })
    .await?;

    Ok(redirect!(index).with("status", "Balasan ticket berhasil dikirim."))
}

pub async fn update_status(
    Authenticated(user): Authenticated<User>,
    mut support_ticket: SupportTicket,
    req: ValidRequest<UpdateTicketStatusInput>,
) -> laravel::Result<Redirect> {
    if support_ticket.deleted_at.is_some() {
        laravel::abort!(404);
    }
    if !can_access_ticket(&user, &support_ticket) {
        laravel::abort!(403);
    }

    let (form, _request) = req.into_parts();
    let status = match form.status.trim().to_ascii_lowercase().as_str() {
        "in_progress" => "in_progress",
        "resolved" => "resolved",
        "closed" => "closed",
        _ => "open",
    };

    update!(support_ticket {
        status: status.to_owned(),
        updated_by: Some(user.id),
    })
    .await?;

    Ok(redirect!(index).with("status", "Status ticket diperbarui."))
}

async fn save_safe_ticket_attachment(file: UploadedFile) -> Result<(String, String), &'static str> {
    if file.size() == 0 || file.size() > MAX_ATTACHMENT_BYTES {
        return Err("Ukuran lampiran maksimal 8 MB.");
    }

    let orig_name = security::strict_sanitize_plain(file.client_name(), 160);
    let orig_ext = orig_name
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();

    let bytes = file
        .bytes()
        .await
        .map_err(|_| "Gagal membaca file lampiran.")?;

    let ext = detect_safe_attachment_ext(&bytes, &orig_ext).ok_or(
        "Format lampiran tidak diizinkan. Gunakan JPG, PNG, WebP, PDF, DOCX, atau XLSX asli.",
    )?;

    let hex: String = {
        let mut rng = rand::rng();
        let b: [u8; 12] = rng.random();
        b.iter().map(|v| format!("{v:02x}")).collect()
    };
    let filename = format!("ticket_{hex}.{ext}");
    let dir = PathBuf::from("public").join("uploads").join("tickets");
    tokio::fs::create_dir_all(&dir)
        .await
        .map_err(|_| "Gagal menyiapkan folder lampiran.")?;
    tokio::fs::write(dir.join(&filename), &bytes)
        .await
        .map_err(|_| "Gagal menyimpan file lampiran.")?;

    let display_name = if orig_name.is_empty() {
        filename.clone()
    } else {
        orig_name
    };

    Ok((format!("/uploads/tickets/{filename}"), display_name))
}

fn detect_safe_attachment_ext(bytes: &[u8], orig_ext: &str) -> Option<&'static str> {
    // PNG
    if bytes.len() >= 8 && bytes[..8] == [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A] {
        return Some("png");
    }
    // JPG
    if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
        return Some("jpg");
    }
    // WebP
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some("webp");
    }
    // PDF
    if bytes.len() >= 5 && &bytes[0..5] == b"%PDF-" {
        return Some("pdf");
    }
    // OOXML (DOCX / XLSX) ZIP signature
    if bytes.len() >= 4 && &bytes[0..4] == b"PK\x03\x04" {
        return match orig_ext {
            "docx" => Some("docx"),
            "xlsx" => Some("xlsx"),
            _ => None,
        };
    }
    None
}

fn detect_rich_html_attack(raw: &str) -> Option<&'static str> {
    let lower = raw.to_ascii_lowercase();
    for pat in [
        "<script",
        "</script",
        "<iframe",
        "<object",
        "<embed",
        "<svg",
        "javascript:",
        "vbscript:",
        "data:text/html",
        "onerror=",
        "onload=",
        "onclick=",
        "onmouseover=",
        "onfocus=",
        "document.cookie",
        "window.location",
        "eval(",
    ] {
        if lower.contains(pat) {
            return Some("xss_rich_html");
        }
    }
    None
}

fn sanitize_safe_rich_html(raw: &str) -> String {
    // Izinkan hanya tag formatting aman tanpa atribut berbahaya
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '<' {
            let mut tag_buf = String::new();
            let mut closed = false;
            for tc in chars.by_ref() {
                if tc == '>' {
                    closed = true;
                    break;
                }
                if tag_buf.len() < 120 {
                    tag_buf.push(tc);
                }
            }
            if !closed {
                continue;
            }
            let trimmed = tag_buf.trim();
            let is_closing = trimmed.starts_with('/');
            let name_part = trimmed
                .trim_start_matches('/')
                .trim_end_matches('/')
                .split_whitespace()
                .next()
                .unwrap_or("")
                .to_ascii_lowercase();
            let allowed = matches!(
                name_part.as_str(),
                "p" | "br" | "b" | "strong" | "i" | "em" | "u" | "ul" | "ol" | "li" | "h3" | "h4" | "blockquote" | "div"
            );
            if allowed {
                if name_part == "br" {
                    out.push_str("<br>");
                } else if is_closing {
                    out.push_str(&format!("</{name_part}>"));
                } else {
                    out.push_str(&format!("<{name_part}>"));
                }
            }
        } else if !c.is_control() || matches!(c, '\n' | '\r' | '\t') {
            out.push(c);
        }
    }
    out.chars().take(12000).collect()
}

fn can_access_ticket(user: &User, t: &SupportTicket) -> bool {
    if user.role == "super_admin" {
        return true;
    }
    if t.sender_user_id == user.id || t.target_user_id == Some(user.id) {
        return true;
    }

    let my_dist = user
        .district_name
        .as_deref()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    let my_vil = user
        .village_name
        .as_deref()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();

    let t_dist = t
        .target_district
        .as_deref()
        .or(t.sender_district.as_deref())
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    let t_vil = t
        .target_village
        .as_deref()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();

    if user.role == "admin_kecamatan" {
        if !my_dist.is_empty() && t_dist == my_dist {
            return true;
        }
        return t.target_role == "admin_kecamatan" && t.target_district.is_none();
    }

    if t.target_role == user.role {
        let dist_ok = t.target_district.is_none() || (!my_dist.is_empty() && t_dist == my_dist);
        let vil_ok = t.target_village.is_none() || (!my_vil.is_empty() && t_vil == my_vil);
        return dist_ok && vil_ok;
    }

    false
}
