use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::validation::{ValidRequest, invalid};
use serde_json::json;

use crate::models::{ActivityLog, Agenda, User};

#[laravel::input]
#[validate(authenticated)]
pub struct AgendaInput {
    #[validate(required, min_length(5), max_length(255))]
    pub title: String,
    #[validate(required, min_length(2), max_length(30))]
    pub category: String,
    #[validate(required, min_length(3), max_length(200))]
    pub organizer: String,
    #[validate(required, min_length(3), max_length(255))]
    pub location: String,
    #[serde(default)]
    pub maps_url: Option<String>,
    #[validate(required, min_length(10), max_length(600))]
    pub summary: String,
    #[validate(required, min_length(15))]
    pub description: String,
    #[validate(required)]
    pub start_at: String,
    #[validate(required)]
    pub end_at: String,
    #[serde(default)]
    pub is_published: bool,
}

pub async fn index(_user: Authenticated<User>) -> laravel::Result<Page> {
    Agenda::seed_defaults_if_empty().await?;

    let now: Timestamp = laravel::now().into();
    let raw = Agenda::query()
        .filter(Agenda::deleted_at.is_null())
        .order_by(Agenda::start_at.desc())
        .get()
        .await?;

    let agendas: Vec<serde_json::Value> = raw
        .iter()
        .map(|a| {
            json!({
                "id": a.id,
                "title": a.title,
                "slug": a.slug,
                "category": a.category,
                "organizer": a.organizer,
                "location": a.location,
                "maps_url": a.maps_url,
                "summary": a.summary,
                "description": a.description,
                "start_at": a.start_at,
                "end_at": a.end_at,
                "status": a.status_at(now),
                "is_published": a.is_published,
            })
        })
        .collect();

    Ok(inertia::render("Admin/Agendas/Index", props! { agendas }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<AgendaInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();

    let start_at = parse_wib_datetime(&form.start_at)
        .ok_or_else(|| ())
        .unwrap_or_else(|_| laravel::now().into());
    let Some(parsed_start) = parse_wib_datetime(&form.start_at) else {
        invalid!(start_at => "Format tanggal & waktu mulai tidak valid.");
    };
    let Some(parsed_end) = parse_wib_datetime(&form.end_at) else {
        invalid!(end_at => "Format tanggal & waktu selesai tidak valid.");
    };
    let _ = start_at;
    if parsed_end < parsed_start {
        invalid!(end_at => "Waktu selesai harus setelah waktu mulai.");
    }

    let title = sanitize_plain(&form.title, 255);
    let category = sanitize_plain(&form.category, 30).to_uppercase();
    let organizer = sanitize_plain(&form.organizer, 200);
    let location = sanitize_plain(&form.location, 255);
    let maps_url = form
        .maps_url
        .as_deref()
        .map(|s| s.trim())
        .filter(|s| s.starts_with("https://") || s.starts_with("http://"))
        .map(|s| s.chars().take(500).collect::<String>());
    let summary = sanitize_plain(&form.summary, 600);
    let description = sanitize_body(&form.description);
    let slug = generate_unique_slug(&title, None).await?;

    let created = create!(Agenda {
        title: title.clone(),
        slug: slug.clone(),
        category,
        organizer,
        location,
        maps_url,
        summary,
        description,
        start_at: parsed_start,
        end_at: parsed_end,
        is_published: form.is_published,
        created_by: Some(user.id),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "agenda.created",
        format!("Menambahkan agenda baru: \"{title}\"."),
        Some(json!({ "id": created.id, "slug": slug })),
    )
    .await;

    Ok(redirect!(index).with("status", "Agenda berhasil ditambahkan."))
}

pub async fn update_item(
    Authenticated(user): Authenticated<User>,
    mut agenda: Agenda,
    req: ValidRequest<AgendaInput>,
) -> laravel::Result<Redirect> {
    if agenda.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let (form, request) = req.into_parts();

    let Some(parsed_start) = parse_wib_datetime(&form.start_at) else {
        invalid!(start_at => "Format tanggal & waktu mulai tidak valid.");
    };
    let Some(parsed_end) = parse_wib_datetime(&form.end_at) else {
        invalid!(end_at => "Format tanggal & waktu selesai tidak valid.");
    };
    if parsed_end < parsed_start {
        invalid!(end_at => "Waktu selesai harus setelah waktu mulai.");
    }

    let agenda_id = agenda.id;
    let title = sanitize_plain(&form.title, 255);
    let category = sanitize_plain(&form.category, 30).to_uppercase();
    let organizer = sanitize_plain(&form.organizer, 200);
    let location = sanitize_plain(&form.location, 255);
    let maps_url = form
        .maps_url
        .as_deref()
        .map(|s| s.trim())
        .filter(|s| s.starts_with("https://") || s.starts_with("http://"))
        .map(|s| s.chars().take(500).collect::<String>());
    let summary = sanitize_plain(&form.summary, 600);
    let description = sanitize_body(&form.description);

    let slug = if title != agenda.title {
        generate_unique_slug(&title, Some(agenda_id)).await?
    } else {
        agenda.slug.clone()
    };

    update!(agenda {
        title: title.clone(),
        slug: slug.clone(),
        category,
        organizer,
        location,
        maps_url,
        summary,
        description,
        start_at: parsed_start,
        end_at: parsed_end,
        is_published: form.is_published,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "agenda.updated",
        format!("Memperbarui agenda: \"{title}\"."),
        Some(json!({ "id": agenda_id, "slug": slug })),
    )
    .await;

    Ok(redirect!(index).with("status", "Agenda berhasil diperbarui."))
}

pub async fn toggle(
    Authenticated(user): Authenticated<User>,
    mut agenda: Agenda,
    request: Request,
) -> laravel::Result<Redirect> {
    if agenda.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let next_state = !agenda.is_published;
    let agenda_id = agenda.id;
    let title = agenda.title.clone();

    update!(agenda {
        is_published: next_state,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "agenda.toggled",
        format!(
            "{} agenda: \"{title}\".",
            if next_state { "Mempublikasikan" } else { "Menyembunyikan" }
        ),
        Some(json!({ "id": agenda_id, "is_published": next_state })),
    )
    .await;

    Ok(redirect!(index).with("status", "Status publikasi agenda diperbarui."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut agenda: Agenda,
    request: Request,
) -> laravel::Result<Redirect> {
    if agenda.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let agenda_id = agenda.id;
    let title = agenda.title.clone();

    update!(agenda {
        is_published: false,
        deleted_at: Some(laravel::now()),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "agenda.deleted",
        format!("Menghapus (soft-delete) agenda: \"{title}\"."),
        Some(json!({ "id": agenda_id })),
    )
    .await;

    Ok(redirect!(index).with("status", "Agenda berhasil dihapus."))
}

/// Parse HTML datetime-local ("YYYY-MM-DDTHH:MM" assumed WIB +07:00) or full RFC3339 string.
fn parse_wib_datetime(raw: &str) -> Option<Timestamp> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Ok(ts) = trimmed.parse::<Timestamp>() {
        return Some(ts);
    }
    let normalized = if trimmed.len() == 16 && trimmed.contains('T') {
        format!("{trimmed}:00+07:00")
    } else if trimmed.len() == 19 && trimmed.contains('T') {
        format!("{trimmed}+07:00")
    } else {
        trimmed.to_owned()
    };
    normalized.parse::<Timestamp>().ok()
}

fn sanitize_plain(input: &str, max_chars: usize) -> String {
    let cleaned: String = input
        .chars()
        .filter(|c| !matches!(c, '<' | '>' | '\0'))
        .collect();
    cleaned
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(max_chars)
        .collect()
}

fn sanitize_body(input: &str) -> String {
    input
        .replace('\0', "")
        .replace("<script", "")
        .replace("</script", "")
        .replace("<iframe", "")
        .replace("</iframe", "")
        .trim()
        .to_owned()
}

async fn generate_unique_slug(title: &str, exclude_id: Option<Uuid>) -> laravel::Result<String> {
    let mut base = String::new();
    let mut last_dash = false;
    for ch in title.to_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            base.push(ch);
            last_dash = false;
        } else if !last_dash && !base.is_empty() {
            base.push('-');
            last_dash = true;
        }
    }
    let base = base.trim_matches('-').chars().take(90).collect::<String>();
    let base = if base.is_empty() {
        "agenda-bapperida".to_owned()
    } else {
        base
    };

    let mut candidate = base.clone();
    let mut counter = 2_u32;
    loop {
        let existing = Agenda::query()
            .filter(Agenda::slug.eq(&candidate))
            .first()
            .await?;
        match existing {
            Some(a) if Some(a.id) != exclude_id => {
                candidate = format!("{base}-{counter}");
                counter += 1;
            }
            _ => return Ok(candidate),
        }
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
