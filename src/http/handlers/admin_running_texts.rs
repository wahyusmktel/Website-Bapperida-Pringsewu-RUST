use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use serde_json::json;

use crate::models::{ActivityLog, RunningText, User};

#[laravel::input]
#[validate(authenticated)]
pub struct RunningTextInput {
    #[validate(required, min_length(5), max_length(500))]
    pub content: String,
    #[serde(default)]
    pub link_url: Option<String>,
    #[serde(default)]
    pub sort_order: i32,
    #[serde(default)]
    pub is_active: bool,
}

pub async fn index(_user: Authenticated<User>) -> laravel::Result<Page> {
    RunningText::seed_defaults_if_empty().await?;

    let items = RunningText::query()
        .filter(RunningText::deleted_at.is_null())
        .order_by(RunningText::sort_order.asc())
        .order_by(RunningText::created_at.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "Admin/Beranda/RunningTexts",
        props! { items },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<RunningTextInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();
    let content = sanitize_plain_text(&form.content);

    if content.chars().count() < 5 {
        invalid!(content => "Teks informasi minimal terdiri dari 5 karakter valid.");
    }

    let link_url = sanitize_safe_url(form.link_url.as_deref());
    if form.link_url.as_deref().is_some_and(|v| !v.trim().is_empty()) && link_url.is_none() {
        invalid!(link_url => "Tautan opsional harus diawali dengan /, https://, atau http://");
    }

    let created = create!(RunningText {
        content: content.clone(),
        link_url,
        sort_order: form.sort_order.clamp(0, 9999),
        is_active: form.is_active,
        created_by: Some(user.id),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "running_text.created",
        format!("Menambahkan teks berjalan baru: \"{}\".", truncate(&content, 80)),
        Some(json!({ "id": created.id, "is_active": created.is_active })),
    )
    .await;

    Ok(redirect!(index).with("status", "Teks berjalan berhasil ditambahkan."))
}

pub async fn update_item(
    Authenticated(user): Authenticated<User>,
    mut running_text: RunningText,
    req: ValidRequest<RunningTextInput>,
) -> laravel::Result<Redirect> {
    if running_text.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let (form, request) = req.into_parts();
    let content = sanitize_plain_text(&form.content);

    if content.chars().count() < 5 {
        invalid!(content => "Teks informasi minimal terdiri dari 5 karakter valid.");
    }

    let link_url = sanitize_safe_url(form.link_url.as_deref());
    if form.link_url.as_deref().is_some_and(|v| !v.trim().is_empty()) && link_url.is_none() {
        invalid!(link_url => "Tautan opsional harus diawali dengan /, https://, atau http://");
    }

    let item_id = running_text.id;
    update!(running_text {
        content: content.clone(),
        link_url,
        sort_order: form.sort_order.clamp(0, 9999),
        is_active: form.is_active,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "running_text.updated",
        format!("Memperbarui teks berjalan: \"{}\".", truncate(&content, 80)),
        Some(json!({ "id": item_id, "is_active": form.is_active })),
    )
    .await;

    Ok(redirect!(index).with("status", "Teks berjalan berhasil diperbarui."))
}

pub async fn toggle(
    Authenticated(user): Authenticated<User>,
    mut running_text: RunningText,
    request: Request,
) -> laravel::Result<Redirect> {
    if running_text.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let next_state = !running_text.is_active;
    let item_id = running_text.id;
    let snippet = truncate(&running_text.content, 70);

    update!(running_text {
        is_active: next_state,
        updated_by: Some(user.id),
    })
    .await?;

    let status_label = if next_state { "diaktifkan" } else { "dinonaktifkan" };
    record_log(
        &request,
        &user,
        "running_text.toggled",
        format!("Teks berjalan \"{snippet}\" {status_label}."),
        Some(json!({ "id": item_id, "is_active": next_state })),
    )
    .await;

    Ok(redirect!(index).with("status", format!("Teks berjalan berhasil {status_label}.")))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut running_text: RunningText,
    request: Request,
) -> laravel::Result<Redirect> {
    if running_text.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let item_id = running_text.id;
    let snippet = truncate(&running_text.content, 70);

    // Soft delete sesuai standar Audit IT ISO
    update!(running_text {
        is_active: false,
        deleted_at: Some(laravel::now()),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "running_text.deleted",
        format!("Menghapus (soft-delete) teks berjalan: \"{snippet}\"."),
        Some(json!({ "id": item_id })),
    )
    .await;

    Ok(redirect!(index).with("status", "Teks berjalan berhasil dihapus."))
}

fn sanitize_plain_text(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut in_tag = false;
    for ch in raw.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag && !ch.is_control() => out.push(ch),
            _ if !in_tag && (ch == '\n' || ch == '\r' || ch == '\t') => out.push(' '),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn sanitize_safe_url(raw: Option<&str>) -> Option<String> {
    let trimmed = raw?.trim();
    if trimmed.is_empty() || trimmed.len() > 500 {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("https://")
        || lower.starts_with("http://")
        || (trimmed.starts_with('/') && !trimmed.starts_with("//"))
    {
        Some(trimmed.to_owned())
    } else {
        None
    }
}

fn truncate(s: &str, max_chars: usize) -> String {
    let mut chars = s.chars();
    let head: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{head}…")
    } else {
        head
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
