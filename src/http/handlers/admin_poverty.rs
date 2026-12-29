use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::models::{ActivityLog, PovertyProgram, PovertyTrend, User};

#[laravel::input]
#[validate(authenticated)]
pub struct PovertyTrendInput {
    pub year: i32,
    pub poverty_rate: f64,
    pub poor_population_thousands: f64,
    pub poverty_line_idr: i32,
    pub depth_index_p1: f64,
    pub severity_index_p2: f64,
    pub target_rate: f64,
    #[serde(default)]
    pub notes: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct PovertyProgramInput {
    #[validate(required, min_length(3), max_length(40))]
    pub pillar: String,
    #[validate(required, min_length(3), max_length(220))]
    pub title: String,
    #[serde(default)]
    pub accent_color: String,
    #[serde(default)]
    pub target_group: String,
    pub progress_percent: f64,
    #[serde(default)]
    pub lead_opd: String,
    #[validate(required, min_length(10), max_length(1000))]
    pub summary: String,
    #[serde(default)]
    pub sort_order: i32,
    #[serde(default)]
    pub is_active: bool,
}

pub async fn index(_user: Authenticated<User>) -> laravel::Result<Page> {
    PovertyTrend::seed_defaults_if_empty().await?;

    let trends = PovertyTrend::query()
        .filter(PovertyTrend::deleted_at.is_null())
        .order_by(PovertyTrend::year.desc())
        .get()
        .await?;

    let programs = PovertyProgram::query()
        .filter(PovertyProgram::deleted_at.is_null())
        .order_by(PovertyProgram::sort_order.asc())
        .order_by(PovertyProgram::created_at.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "Admin/Poverty/Index",
        props! {
            trends,
            programs,
        },
    ))
}

pub async fn store_trend(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<PovertyTrendInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();
    let year = form.year.clamp(2015, 2045);
    let notes = form
        .notes
        .as_deref()
        .map(|s| sanitize(s, 255))
        .filter(|s| !s.is_empty());

    let created = create!(PovertyTrend {
        year,
        poverty_rate: form.poverty_rate.clamp(0.0, 100.0),
        poor_population_thousands: form.poor_population_thousands.max(0.0),
        poverty_line_idr: form.poverty_line_idr.max(0),
        depth_index_p1: form.depth_index_p1.clamp(0.0, 100.0),
        severity_index_p2: form.severity_index_p2.clamp(0.0, 100.0),
        target_rate: form.target_rate.clamp(0.0, 100.0),
        notes,
        created_by: Some(user.id),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "poverty_trend.created",
        format!("Menambahkan data kemiskinan BPS tahun {year}."),
        Some(json!({ "id": created.id, "year": year })),
    )
    .await;

    Ok(redirect!(index).with("status", "Data tren kemiskinan tahunan berhasil ditambahkan."))
}

pub async fn update_trend(
    Authenticated(user): Authenticated<User>,
    mut poverty_trend: PovertyTrend,
    req: ValidRequest<PovertyTrendInput>,
) -> laravel::Result<Redirect> {
    if poverty_trend.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let (form, request) = req.into_parts();
    let tid = poverty_trend.id;
    let year = form.year.clamp(2015, 2045);
    let notes = form
        .notes
        .as_deref()
        .map(|s| sanitize(s, 255))
        .filter(|s| !s.is_empty());

    update!(poverty_trend {
        year,
        poverty_rate: form.poverty_rate.clamp(0.0, 100.0),
        poor_population_thousands: form.poor_population_thousands.max(0.0),
        poverty_line_idr: form.poverty_line_idr.max(0),
        depth_index_p1: form.depth_index_p1.clamp(0.0, 100.0),
        severity_index_p2: form.severity_index_p2.clamp(0.0, 100.0),
        target_rate: form.target_rate.clamp(0.0, 100.0),
        notes,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "poverty_trend.updated",
        format!("Memperbarui data kemiskinan BPS tahun {year}."),
        Some(json!({ "id": tid, "year": year })),
    )
    .await;

    Ok(redirect!(index).with("status", "Data tren kemiskinan tahunan berhasil diperbarui."))
}

pub async fn destroy_trend(
    Authenticated(user): Authenticated<User>,
    mut poverty_trend: PovertyTrend,
    request: Request,
) -> laravel::Result<Redirect> {
    if poverty_trend.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let tid = poverty_trend.id;
    let year = poverty_trend.year;

    update!(poverty_trend {
        deleted_at: Some(laravel::now()),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "poverty_trend.deleted",
        format!("Menghapus (soft-delete) data kemiskinan tahun {year}."),
        Some(json!({ "id": tid, "year": year })),
    )
    .await;

    Ok(redirect!(index).with("status", "Data tren kemiskinan berhasil dihapus."))
}

pub async fn store_program(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<PovertyProgramInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();
    let pillar = normalize_pillar(&form.pillar);
    let title = sanitize(&form.title, 220);
    let accent_color = normalize_hex(&form.accent_color);
    let target_group = sanitize(&form.target_group, 150);
    let lead_opd = sanitize(&form.lead_opd, 200);
    let summary = sanitize_body(&form.summary);

    let created = create!(PovertyProgram {
        pillar: pillar.to_owned(),
        title: title.clone(),
        accent_color,
        target_group,
        progress_percent: form.progress_percent.clamp(0.0, 100.0),
        lead_opd,
        summary,
        sort_order: form.sort_order,
        is_active: form.is_active,
        created_by: Some(user.id),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "poverty_program.created",
        format!("Menambahkan program penanggulangan kemiskinan: \"{title}\"."),
        Some(json!({ "id": created.id, "pillar": pillar })),
    )
    .await;

    Ok(redirect!(index).with("status", "Program penanggulangan kemiskinan berhasil ditambahkan."))
}

pub async fn update_program(
    Authenticated(user): Authenticated<User>,
    mut poverty_program: PovertyProgram,
    req: ValidRequest<PovertyProgramInput>,
) -> laravel::Result<Redirect> {
    if poverty_program.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let (form, request) = req.into_parts();
    let pid = poverty_program.id;
    let pillar = normalize_pillar(&form.pillar);
    let title = sanitize(&form.title, 220);
    let accent_color = normalize_hex(&form.accent_color);
    let target_group = sanitize(&form.target_group, 150);
    let lead_opd = sanitize(&form.lead_opd, 200);
    let summary = sanitize_body(&form.summary);

    update!(poverty_program {
        pillar: pillar.to_owned(),
        title: title.clone(),
        accent_color,
        target_group,
        progress_percent: form.progress_percent.clamp(0.0, 100.0),
        lead_opd,
        summary,
        sort_order: form.sort_order,
        is_active: form.is_active,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "poverty_program.updated",
        format!("Memperbarui program penanggulangan kemiskinan: \"{title}\"."),
        Some(json!({ "id": pid })),
    )
    .await;

    Ok(redirect!(index).with("status", "Program penanggulangan kemiskinan berhasil diperbarui."))
}

pub async fn toggle_program(
    Authenticated(user): Authenticated<User>,
    mut poverty_program: PovertyProgram,
    request: Request,
) -> laravel::Result<Redirect> {
    if poverty_program.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let next_active = !poverty_program.is_active;
    let pid = poverty_program.id;
    let title = poverty_program.title.clone();

    update!(poverty_program {
        is_active: next_active,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "poverty_program.toggled",
        format!(
            "{} program kemiskinan: \"{title}\".",
            if next_active { "Menampilkan" } else { "Menyembunyikan" }
        ),
        Some(json!({ "id": pid, "is_active": next_active })),
    )
    .await;

    Ok(redirect!(index).with("status", "Status tampilan program kemiskinan diperbarui."))
}

pub async fn destroy_program(
    Authenticated(user): Authenticated<User>,
    mut poverty_program: PovertyProgram,
    request: Request,
) -> laravel::Result<Redirect> {
    if poverty_program.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let pid = poverty_program.id;
    let title = poverty_program.title.clone();

    update!(poverty_program {
        is_active: false,
        deleted_at: Some(laravel::now()),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "poverty_program.deleted",
        format!("Menghapus (soft-delete) program kemiskinan: \"{title}\"."),
        Some(json!({ "id": pid })),
    )
    .await;

    Ok(redirect!(index).with("status", "Program kemiskinan berhasil dihapus."))
}

fn normalize_pillar(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "perlindungan_sosial" => "perlindungan_sosial",
        "pemberdayaan_ekonomi" => "pemberdayaan_ekonomi",
        "infrastruktur_dasar" => "infrastruktur_dasar",
        "kolaborasi_tkpkd" => "kolaborasi_tkpkd",
        _ => "perlindungan_sosial",
    }
}

fn normalize_hex(raw: &str) -> String {
    let s = raw.trim();
    if s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit()) {
        s.to_ascii_uppercase()
    } else {
        "#024425".to_owned()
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
