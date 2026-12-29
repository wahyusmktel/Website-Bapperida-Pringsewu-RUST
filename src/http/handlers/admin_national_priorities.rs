use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::models::{ActivityLog, NationalPriority, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NationalPriorityInput {
    #[validate(required, min_length(2), max_length(20))]
    pub code: String,
    #[validate(required, min_length(3), max_length(200))]
    pub title: String,
    #[validate(required, min_length(10))]
    pub description: String,
    #[serde(default)]
    pub realization_percent: i32,
    #[serde(default)]
    pub target_percent: i32,
    #[serde(default)]
    pub status_indicator: String,
    #[serde(default)]
    pub icon_key: String,
    #[serde(default)]
    pub period_label: String,
    #[serde(default)]
    pub regional_alignment: Option<String>,
    #[serde(default)]
    pub sort_order: i32,
    #[serde(default)]
    pub is_active: bool,
}

pub async fn index(_user: Authenticated<User>) -> laravel::Result<Page> {
    NationalPriority::seed_defaults_if_empty().await?;

    let items = NationalPriority::query()
        .filter(NationalPriority::deleted_at.is_null())
        .order_by(NationalPriority::sort_order.asc())
        .order_by(NationalPriority::created_at.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "Admin/NationalPriorities/Index",
        props! { items },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<NationalPriorityInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();

    let code = sanitize(&form.code, 20).to_uppercase();
    let title = sanitize(&form.title, 200);
    let description = sanitize_body(&form.description);
    let status_indicator = normalize_status(&form.status_indicator);
    let icon_key = normalize_icon(&form.icon_key);
    let period_label = {
        let p = sanitize(&form.period_label, 60);
        if p.is_empty() {
            "RPJMN 2025–2029".to_owned()
        } else {
            p
        }
    };
    let regional_alignment = form
        .regional_alignment
        .as_deref()
        .map(|s| sanitize(s, 220))
        .filter(|s| !s.is_empty());

    let created = create!(NationalPriority {
        code: code.clone(),
        title: title.clone(),
        description,
        realization_percent: form.realization_percent.clamp(0, 100),
        target_percent: form.target_percent.clamp(1, 100),
        status_indicator: status_indicator.to_owned(),
        icon_key: icon_key.to_owned(),
        period_label,
        regional_alignment,
        sort_order: form.sort_order,
        is_active: form.is_active,
        created_by: Some(user.id),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "national_priority.created",
        format!("Menambahkan prioritas nasional {code}: \"{title}\"."),
        Some(json!({ "id": created.id, "code": code })),
    )
    .await;

    Ok(redirect!(index).with("status", "Prioritas nasional berhasil ditambahkan."))
}

pub async fn update_item(
    Authenticated(user): Authenticated<User>,
    mut national_priority: NationalPriority,
    req: ValidRequest<NationalPriorityInput>,
) -> laravel::Result<Redirect> {
    if national_priority.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let (form, request) = req.into_parts();
    let nid = national_priority.id;

    let code = sanitize(&form.code, 20).to_uppercase();
    let title = sanitize(&form.title, 200);
    let description = sanitize_body(&form.description);
    let status_indicator = normalize_status(&form.status_indicator);
    let icon_key = normalize_icon(&form.icon_key);
    let period_label = {
        let p = sanitize(&form.period_label, 60);
        if p.is_empty() {
            "RPJMN 2025–2029".to_owned()
        } else {
            p
        }
    };
    let regional_alignment = form
        .regional_alignment
        .as_deref()
        .map(|s| sanitize(s, 220))
        .filter(|s| !s.is_empty());

    update!(national_priority {
        code: code.clone(),
        title: title.clone(),
        description,
        realization_percent: form.realization_percent.clamp(0, 100),
        target_percent: form.target_percent.clamp(1, 100),
        status_indicator: status_indicator.to_owned(),
        icon_key: icon_key.to_owned(),
        period_label,
        regional_alignment,
        sort_order: form.sort_order,
        is_active: form.is_active,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "national_priority.updated",
        format!("Memperbarui prioritas nasional {code}: \"{title}\"."),
        Some(json!({ "id": nid, "code": code })),
    )
    .await;

    Ok(redirect!(index).with("status", "Prioritas nasional berhasil diperbarui."))
}

pub async fn toggle(
    Authenticated(user): Authenticated<User>,
    mut national_priority: NationalPriority,
    request: Request,
) -> laravel::Result<Redirect> {
    if national_priority.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let next_active = !national_priority.is_active;
    let nid = national_priority.id;
    let title = national_priority.title.clone();

    update!(national_priority {
        is_active: next_active,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "national_priority.toggled",
        format!(
            "{} prioritas nasional: \"{title}\".",
            if next_active { "Mengaktifkan" } else { "Menyembunyikan" }
        ),
        Some(json!({ "id": nid, "is_active": next_active })),
    )
    .await;

    Ok(redirect!(index).with("status", "Status prioritas nasional diperbarui."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut national_priority: NationalPriority,
    request: Request,
) -> laravel::Result<Redirect> {
    if national_priority.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let nid = national_priority.id;
    let title = national_priority.title.clone();

    update!(national_priority {
        is_active: false,
        deleted_at: Some(laravel::now()),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "national_priority.deleted",
        format!("Menghapus (soft-delete) prioritas nasional: \"{title}\"."),
        Some(json!({ "id": nid })),
    )
    .await;

    Ok(redirect!(index).with("status", "Prioritas nasional berhasil dihapus."))
}

fn normalize_status(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "stagnant" => "stagnant",
        "negative" => "negative",
        _ => "positive",
    }
}

fn normalize_icon(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "chart" => "chart",
        "map" => "map",
        "users" => "users",
        "heart" => "heart",
        "road" => "road",
        "leaf" => "leaf",
        "shield" => "shield",
        "scale" => "scale",
        "landmark" => "landmark",
        _ => "chart",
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
