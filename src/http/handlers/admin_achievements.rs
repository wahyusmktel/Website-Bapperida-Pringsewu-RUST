use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::models::{ActivityLog, DevelopmentAchievement, DevelopmentTrend, User};

#[laravel::input]
#[validate(authenticated)]
pub struct IndicatorInput {
    #[validate(required, min_length(2), max_length(40))]
    pub section: String,
    #[validate(required, min_length(2), max_length(40))]
    pub code: String,
    #[validate(required, min_length(3), max_length(200))]
    pub title: String,
    #[validate(required, min_length(1), max_length(80))]
    pub value_display: String,
    #[serde(default)]
    pub numeric_value: f64,
    #[serde(default)]
    pub unit: String,
    #[serde(default)]
    pub delta_label: Option<String>,
    #[serde(default)]
    pub target_label: Option<String>,
    #[serde(default)]
    pub progress_percent: i32,
    #[serde(default)]
    pub status_tone: String,
    #[serde(default)]
    pub year: i32,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub sort_order: i32,
    #[serde(default)]
    pub is_active: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct TrendInput {
    #[validate(required, min_length(2), max_length(40))]
    pub indicator_code: String,
    #[validate(required, min_length(3), max_length(160))]
    pub indicator_name: String,
    #[serde(default)]
    pub unit: String,
    pub year: i32,
    pub realization: f64,
    pub target: f64,
    #[serde(default)]
    pub sort_order: i32,
}

pub async fn index(_user: Authenticated<User>) -> laravel::Result<Page> {
    DevelopmentAchievement::seed_defaults_if_empty().await?;

    let indicators = DevelopmentAchievement::query()
        .filter(DevelopmentAchievement::deleted_at.is_null())
        .order_by(DevelopmentAchievement::section.asc())
        .order_by(DevelopmentAchievement::sort_order.asc())
        .get()
        .await?;

    let trends = DevelopmentTrend::query()
        .filter(DevelopmentTrend::deleted_at.is_null())
        .order_by(DevelopmentTrend::indicator_code.asc())
        .order_by(DevelopmentTrend::year.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "Admin/Achievements/Index",
        props! {
            indicators,
            trends,
        },
    ))
}

pub async fn store_indicator(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<IndicatorInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();

    let section = normalize_section(&form.section);
    let code = sanitize(&form.code, 40).to_uppercase();
    let title = sanitize(&form.title, 200);
    let value_display = sanitize(&form.value_display, 80);
    let unit = sanitize(&form.unit, 30);
    let delta_label = clean_opt(form.delta_label.as_deref(), 120);
    let target_label = clean_opt(form.target_label.as_deref(), 120);
    let notes = clean_opt(form.notes.as_deref(), 500);
    let status_tone = normalize_tone(&form.status_tone);
    let progress = form.progress_percent.clamp(0, 100);
    let year = if form.year >= 2000 && form.year <= 2100 {
        form.year
    } else {
        2025
    };

    let created = create!(DevelopmentAchievement {
        section: section.to_owned(),
        code: code.clone(),
        title: title.clone(),
        value_display,
        numeric_value: form.numeric_value,
        unit,
        delta_label,
        target_label,
        progress_percent: progress,
        status_tone: status_tone.to_owned(),
        year,
        notes,
        sort_order: form.sort_order,
        is_active: form.is_active,
        created_by: Some(user.id),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "achievement.created",
        format!("Menambahkan indikator capaian pembangunan: \"{title}\"."),
        Some(json!({ "id": created.id, "code": code })),
    )
    .await;

    Ok(redirect!(index).with("status", "Indikator capaian pembangunan berhasil ditambahkan."))
}

pub async fn update_indicator(
    Authenticated(user): Authenticated<User>,
    mut achievement: DevelopmentAchievement,
    req: ValidRequest<IndicatorInput>,
) -> laravel::Result<Redirect> {
    if achievement.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let (form, request) = req.into_parts();
    let aid = achievement.id;

    let section = normalize_section(&form.section);
    let code = sanitize(&form.code, 40).to_uppercase();
    let title = sanitize(&form.title, 200);
    let value_display = sanitize(&form.value_display, 80);
    let unit = sanitize(&form.unit, 30);
    let delta_label = clean_opt(form.delta_label.as_deref(), 120);
    let target_label = clean_opt(form.target_label.as_deref(), 120);
    let notes = clean_opt(form.notes.as_deref(), 500);
    let status_tone = normalize_tone(&form.status_tone);
    let progress = form.progress_percent.clamp(0, 100);
    let year = if form.year >= 2000 && form.year <= 2100 {
        form.year
    } else {
        achievement.year
    };

    update!(achievement {
        section: section.to_owned(),
        code: code.clone(),
        title: title.clone(),
        value_display,
        numeric_value: form.numeric_value,
        unit,
        delta_label,
        target_label,
        progress_percent: progress,
        status_tone: status_tone.to_owned(),
        year,
        notes,
        sort_order: form.sort_order,
        is_active: form.is_active,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "achievement.updated",
        format!("Memperbarui indikator capaian pembangunan: \"{title}\"."),
        Some(json!({ "id": aid, "code": code })),
    )
    .await;

    Ok(redirect!(index).with("status", "Indikator capaian pembangunan berhasil diperbarui."))
}

pub async fn toggle_indicator(
    Authenticated(user): Authenticated<User>,
    mut achievement: DevelopmentAchievement,
    request: Request,
) -> laravel::Result<Redirect> {
    if achievement.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let next_active = !achievement.is_active;
    let aid = achievement.id;
    let title = achievement.title.clone();

    update!(achievement {
        is_active: next_active,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "achievement.toggled",
        format!(
            "{} indikator capaian: \"{title}\".",
            if next_active { "Mengaktifkan" } else { "Menyembunyikan" }
        ),
        Some(json!({ "id": aid, "is_active": next_active })),
    )
    .await;

    Ok(redirect!(index).with("status", "Status tampilan indikator diperbarui."))
}

pub async fn destroy_indicator(
    Authenticated(user): Authenticated<User>,
    mut achievement: DevelopmentAchievement,
    request: Request,
) -> laravel::Result<Redirect> {
    if achievement.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let aid = achievement.id;
    let title = achievement.title.clone();

    update!(achievement {
        is_active: false,
        deleted_at: Some(laravel::now()),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "achievement.deleted",
        format!("Menghapus (soft-delete) indikator capaian: \"{title}\"."),
        Some(json!({ "id": aid })),
    )
    .await;

    Ok(redirect!(index).with("status", "Indikator capaian berhasil dihapus."))
}

pub async fn store_trend(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<TrendInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();

    let code = sanitize(&form.indicator_code, 40).to_uppercase();
    let name = sanitize(&form.indicator_name, 160);
    let unit = sanitize(&form.unit, 20);
    let year = form.year.clamp(2000, 2100);

    let created = create!(DevelopmentTrend {
        indicator_code: code.clone(),
        indicator_name: name.clone(),
        unit,
        year,
        realization: form.realization,
        target: form.target,
        sort_order: form.sort_order,
        created_by: Some(user.id),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "achievement_trend.created",
        format!("Menambahkan data grafik tren {code} tahun {year}."),
        Some(json!({ "id": created.id, "code": code, "year": year })),
    )
    .await;

    Ok(redirect!(index).with("status", "Data grafik tren berhasil ditambahkan."))
}

pub async fn update_trend(
    Authenticated(user): Authenticated<User>,
    mut trend: DevelopmentTrend,
    req: ValidRequest<TrendInput>,
) -> laravel::Result<Redirect> {
    if trend.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let (form, request) = req.into_parts();
    let tid = trend.id;
    let code = sanitize(&form.indicator_code, 40).to_uppercase();
    let name = sanitize(&form.indicator_name, 160);
    let unit = sanitize(&form.unit, 20);
    let year = form.year.clamp(2000, 2100);

    update!(trend {
        indicator_code: code.clone(),
        indicator_name: name,
        unit,
        year,
        realization: form.realization,
        target: form.target,
        sort_order: form.sort_order,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "achievement_trend.updated",
        format!("Memperbarui data grafik tren {code} tahun {year}."),
        Some(json!({ "id": tid, "code": code, "year": year })),
    )
    .await;

    Ok(redirect!(index).with("status", "Data grafik tren berhasil diperbarui."))
}

pub async fn destroy_trend(
    Authenticated(user): Authenticated<User>,
    mut trend: DevelopmentTrend,
    request: Request,
) -> laravel::Result<Redirect> {
    if trend.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let tid = trend.id;
    let code = trend.indicator_code.clone();
    let year = trend.year;

    update!(trend {
        deleted_at: Some(laravel::now()),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "achievement_trend.deleted",
        format!("Menghapus (soft-delete) data grafik tren {code} tahun {year}."),
        Some(json!({ "id": tid })),
    )
    .await;

    Ok(redirect!(index).with("status", "Data grafik tren berhasil dihapus."))
}

fn normalize_section(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "makro" => "makro",
        "infrastruktur" => "infrastruktur",
        "sosial" => "sosial",
        "ekonomi" => "ekonomi",
        "lingkungan" => "lingkungan",
        _ => "makro",
    }
}

fn normalize_tone(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "warning" => "warning",
        "neutral" => "neutral",
        _ => "positive",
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
