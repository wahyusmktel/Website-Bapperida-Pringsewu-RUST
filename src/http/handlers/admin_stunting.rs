use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::models::{ActivityLog, GisDistrict, StuntingAction, StuntingTrend, User};

#[laravel::input]
#[validate(authenticated)]
pub struct StuntingTrendInput {
    pub year: i32,
    pub ssgi_rate: f64,
    pub eppgbm_rate: f64,
    pub target_rate: f64,
    pub lokus_villages_count: i32,
    #[serde(default)]
    pub notes: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StuntingActionInput {
    #[validate(required, min_length(3), max_length(40))]
    pub category: String,
    pub step_number: i32,
    #[validate(required, min_length(3), max_length(220))]
    pub title: String,
    #[serde(default)]
    pub district_name: Option<String>,
    #[serde(default)]
    pub target_label: Option<String>,
    pub progress_percent: f64,
    #[serde(default)]
    pub lead_opd: String,
    #[validate(required, min_length(10), max_length(1000))]
    pub description: String,
    #[serde(default)]
    pub is_active: bool,
}

pub async fn index(_user: Authenticated<User>) -> laravel::Result<Page> {
    StuntingTrend::seed_defaults_if_empty().await?;
    GisDistrict::seed_defaults_if_empty().await?;

    let trends = StuntingTrend::query()
        .filter(StuntingTrend::deleted_at.is_null())
        .order_by(StuntingTrend::year.desc())
        .get()
        .await?;

    let actions = StuntingAction::query()
        .filter(StuntingAction::deleted_at.is_null())
        .order_by(StuntingAction::category.asc())
        .order_by(StuntingAction::step_number.asc())
        .get()
        .await?;

    let districts = GisDistrict::query()
        .filter(GisDistrict::deleted_at.is_null())
        .order_by(GisDistrict::name.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "Admin/Stunting/Index",
        props! {
            trends,
            actions,
            districts,
        },
    ))
}

pub async fn store_trend(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<StuntingTrendInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();
    let year = form.year.clamp(2015, 2045);
    let notes = form
        .notes
        .as_deref()
        .map(|s| sanitize(s, 255))
        .filter(|s| !s.is_empty());

    let created = create!(StuntingTrend {
        year,
        ssgi_rate: form.ssgi_rate.clamp(0.0, 100.0),
        eppgbm_rate: form.eppgbm_rate.clamp(0.0, 100.0),
        target_rate: form.target_rate.clamp(0.0, 100.0),
        lokus_villages_count: form.lokus_villages_count.max(0),
        notes,
        created_by: Some(user.id),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "stunting_trend.created",
        format!("Menambahkan data tren prevalensi stunting tahun {year}."),
        Some(json!({ "id": created.id, "year": year })),
    )
    .await;

    Ok(redirect!(index).with("status", "Data tren prevalensi stunting berhasil ditambahkan."))
}

pub async fn update_trend(
    Authenticated(user): Authenticated<User>,
    mut stunting_trend: StuntingTrend,
    req: ValidRequest<StuntingTrendInput>,
) -> laravel::Result<Redirect> {
    if stunting_trend.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let (form, request) = req.into_parts();
    let tid = stunting_trend.id;
    let year = form.year.clamp(2015, 2045);
    let notes = form
        .notes
        .as_deref()
        .map(|s| sanitize(s, 255))
        .filter(|s| !s.is_empty());

    update!(stunting_trend {
        year,
        ssgi_rate: form.ssgi_rate.clamp(0.0, 100.0),
        eppgbm_rate: form.eppgbm_rate.clamp(0.0, 100.0),
        target_rate: form.target_rate.clamp(0.0, 100.0),
        lokus_villages_count: form.lokus_villages_count.max(0),
        notes,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "stunting_trend.updated",
        format!("Memperbarui data tren prevalensi stunting tahun {year}."),
        Some(json!({ "id": tid, "year": year })),
    )
    .await;

    Ok(redirect!(index).with("status", "Data tren prevalensi stunting berhasil diperbarui."))
}

pub async fn destroy_trend(
    Authenticated(user): Authenticated<User>,
    mut stunting_trend: StuntingTrend,
    request: Request,
) -> laravel::Result<Redirect> {
    if stunting_trend.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let tid = stunting_trend.id;
    let year = stunting_trend.year;

    update!(stunting_trend {
        deleted_at: Some(laravel::now()),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "stunting_trend.deleted",
        format!("Menghapus (soft-delete) data tren stunting tahun {year}."),
        Some(json!({ "id": tid, "year": year })),
    )
    .await;

    Ok(redirect!(index).with("status", "Data tren stunting berhasil dihapus."))
}

pub async fn store_action(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<StuntingActionInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();
    let category = normalize_category(&form.category);
    let title = sanitize(&form.title, 220);
    let district_name = form
        .district_name
        .as_deref()
        .map(|s| sanitize(s, 100))
        .filter(|s| !s.is_empty());
    let target_label = form
        .target_label
        .as_deref()
        .map(|s| sanitize(s, 120))
        .filter(|s| !s.is_empty());
    let lead_opd = sanitize(&form.lead_opd, 200);
    let description = sanitize_body(&form.description);

    let created = create!(StuntingAction {
        category: category.to_owned(),
        step_number: form.step_number.max(1),
        title: title.clone(),
        district_name,
        target_label,
        progress_percent: form.progress_percent.clamp(0.0, 100.0),
        lead_opd,
        description,
        is_active: form.is_active,
        created_by: Some(user.id),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "stunting_action.created",
        format!("Menambahkan program/aksi stunting: \"{title}\"."),
        Some(json!({ "id": created.id, "category": category })),
    )
    .await;

    Ok(redirect!(index).with("status", "Data aksi/intervensi stunting berhasil ditambahkan."))
}

pub async fn update_action(
    Authenticated(user): Authenticated<User>,
    mut stunting_action: StuntingAction,
    req: ValidRequest<StuntingActionInput>,
) -> laravel::Result<Redirect> {
    if stunting_action.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let (form, request) = req.into_parts();
    let aid = stunting_action.id;
    let category = normalize_category(&form.category);
    let title = sanitize(&form.title, 220);
    let district_name = form
        .district_name
        .as_deref()
        .map(|s| sanitize(s, 100))
        .filter(|s| !s.is_empty());
    let target_label = form
        .target_label
        .as_deref()
        .map(|s| sanitize(s, 120))
        .filter(|s| !s.is_empty());
    let lead_opd = sanitize(&form.lead_opd, 200);
    let description = sanitize_body(&form.description);

    update!(stunting_action {
        category: category.to_owned(),
        step_number: form.step_number.max(1),
        title: title.clone(),
        district_name,
        target_label,
        progress_percent: form.progress_percent.clamp(0.0, 100.0),
        lead_opd,
        description,
        is_active: form.is_active,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "stunting_action.updated",
        format!("Memperbarui program/aksi stunting: \"{title}\"."),
        Some(json!({ "id": aid })),
    )
    .await;

    Ok(redirect!(index).with("status", "Data aksi/intervensi stunting berhasil diperbarui."))
}

pub async fn toggle_action(
    Authenticated(user): Authenticated<User>,
    mut stunting_action: StuntingAction,
    request: Request,
) -> laravel::Result<Redirect> {
    if stunting_action.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let next_active = !stunting_action.is_active;
    let aid = stunting_action.id;
    let title = stunting_action.title.clone();

    update!(stunting_action {
        is_active: next_active,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "stunting_action.toggled",
        format!(
            "{} program stunting: \"{title}\".",
            if next_active { "Menampilkan" } else { "Menyembunyikan" }
        ),
        Some(json!({ "id": aid, "is_active": next_active })),
    )
    .await;

    Ok(redirect!(index).with("status", "Status tampilan program stunting diperbarui."))
}

pub async fn destroy_action(
    Authenticated(user): Authenticated<User>,
    mut stunting_action: StuntingAction,
    request: Request,
) -> laravel::Result<Redirect> {
    if stunting_action.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let aid = stunting_action.id;
    let title = stunting_action.title.clone();

    update!(stunting_action {
        is_active: false,
        deleted_at: Some(laravel::now()),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "stunting_action.deleted",
        format!("Menghapus (soft-delete) program stunting: \"{title}\"."),
        Some(json!({ "id": aid })),
    )
    .await;

    Ok(redirect!(index).with("status", "Data program stunting berhasil dihapus."))
}

fn normalize_category(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "aksi_konvergensi" => "aksi_konvergensi",
        "gizi_spesifik" => "gizi_spesifik",
        "gizi_sensitif" => "gizi_sensitif",
        "lokus_pekon" => "lokus_pekon",
        _ => "aksi_konvergensi",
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
