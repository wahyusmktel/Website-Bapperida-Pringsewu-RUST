use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::models::{ActivityLog, SdgsGoal, SdgsPartnership, SiteSetting, User};

#[laravel::input]
#[validate(authenticated)]
pub struct SdgsGoalInput {
    pub goal_number: i32,
    #[validate(required, min_length(3), max_length(30))]
    pub pillar: String,
    #[validate(required, min_length(3), max_length(200))]
    pub title: String,
    #[serde(default)]
    pub color_hex: String,
    pub target_percent: f64,
    pub achieved_percent: f64,
    pub indicators_count: i32,
    pub indicators_achieved: i32,
    pub data_year: i32,
    #[validate(required, min_length(10), max_length(600))]
    pub summary: String,
    #[serde(default)]
    pub priority_programs: Option<String>,
    #[serde(default)]
    pub lead_opd: String,
    #[serde(default)]
    pub is_priority: bool,
    #[serde(default)]
    pub is_active: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SdgsPartnershipInput {
    #[validate(required, min_length(3), max_length(30))]
    pub platform_type: String,
    #[validate(required, min_length(3), max_length(200))]
    pub partner_name: String,
    #[serde(default)]
    pub role_label: String,
    #[serde(default)]
    pub program_focus: Option<String>,
    #[validate(required, min_length(10), max_length(1000))]
    pub description: String,
    #[serde(default)]
    pub accent_color: String,
    #[serde(default)]
    pub website_url: Option<String>,
    #[serde(default)]
    pub sort_order: i32,
    #[serde(default)]
    pub is_active: bool,
}

pub async fn index(_user: Authenticated<User>) -> laravel::Result<Page> {
    SdgsGoal::seed_defaults_if_empty().await?;
    SdgsPartnership::seed_defaults_if_empty().await?;
    let settings = SiteSetting::current_or_seed().await?;

    let goals = SdgsGoal::query()
        .filter(SdgsGoal::deleted_at.is_null())
        .order_by(SdgsGoal::goal_number.asc())
        .get()
        .await?;

    let partnerships = SdgsPartnership::query()
        .filter(SdgsPartnership::deleted_at.is_null())
        .order_by(SdgsPartnership::sort_order.asc())
        .order_by(SdgsPartnership::created_at.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "Admin/Sdgs/Index",
        props! {
            goals,
            partnerships,
            showSdgsCollaboration => settings.show_sdgs_collaboration,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<SdgsGoalInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();

    let goal_number = form.goal_number.clamp(1, 17);
    let pillar = normalize_pillar(&form.pillar);
    let title = sanitize(&form.title, 200);
    let color_hex = normalize_hex(&form.color_hex);
    let summary = sanitize(&form.summary, 600);
    let priority_programs = form
        .priority_programs
        .as_deref()
        .map(|s| sanitize_body(s))
        .filter(|s| !s.is_empty());
    let lead_opd = sanitize(&form.lead_opd, 200);
    let total_ind = form.indicators_count.max(0);
    let done_ind = form.indicators_achieved.clamp(0, total_ind);
    let year = form.data_year.clamp(2015, 2045);

    let created = create!(SdgsGoal {
        goal_number,
        pillar: pillar.to_owned(),
        title: title.clone(),
        color_hex,
        target_percent: form.target_percent.clamp(0.0, 100.0),
        achieved_percent: form.achieved_percent.clamp(0.0, 100.0),
        indicators_count: total_ind,
        indicators_achieved: done_ind,
        data_year: year,
        summary,
        priority_programs,
        lead_opd,
        is_priority: form.is_priority,
        is_active: form.is_active,
        created_by: Some(user.id),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "sdgs_goal.created",
        format!("Menambahkan Tujuan SDGs #{goal_number}: \"{title}\"."),
        Some(json!({ "id": created.id, "goal_number": goal_number })),
    )
    .await;

    Ok(redirect!(index).with("status", "Tujuan SDGs berhasil ditambahkan."))
}

pub async fn update_item(
    Authenticated(user): Authenticated<User>,
    mut sdgs_goal: SdgsGoal,
    req: ValidRequest<SdgsGoalInput>,
) -> laravel::Result<Redirect> {
    if sdgs_goal.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let (form, request) = req.into_parts();
    let gid = sdgs_goal.id;
    let goal_number = form.goal_number.clamp(1, 17);
    let pillar = normalize_pillar(&form.pillar);
    let title = sanitize(&form.title, 200);
    let color_hex = normalize_hex(&form.color_hex);
    let summary = sanitize(&form.summary, 600);
    let priority_programs = form
        .priority_programs
        .as_deref()
        .map(|s| sanitize_body(s))
        .filter(|s| !s.is_empty());
    let lead_opd = sanitize(&form.lead_opd, 200);
    let total_ind = form.indicators_count.max(0);
    let done_ind = form.indicators_achieved.clamp(0, total_ind);
    let year = form.data_year.clamp(2015, 2045);

    update!(sdgs_goal {
        goal_number,
        pillar: pillar.to_owned(),
        title: title.clone(),
        color_hex,
        target_percent: form.target_percent.clamp(0.0, 100.0),
        achieved_percent: form.achieved_percent.clamp(0.0, 100.0),
        indicators_count: total_ind,
        indicators_achieved: done_ind,
        data_year: year,
        summary,
        priority_programs,
        lead_opd,
        is_priority: form.is_priority,
        is_active: form.is_active,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "sdgs_goal.updated",
        format!("Memperbarui Tujuan SDGs #{goal_number}: \"{title}\"."),
        Some(json!({ "id": gid, "goal_number": goal_number })),
    )
    .await;

    Ok(redirect!(index).with("status", "Data capaian SDGs berhasil diperbarui."))
}

pub async fn toggle(
    Authenticated(user): Authenticated<User>,
    mut sdgs_goal: SdgsGoal,
    request: Request,
) -> laravel::Result<Redirect> {
    if sdgs_goal.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let next_active = !sdgs_goal.is_active;
    let gid = sdgs_goal.id;
    let title = sdgs_goal.title.clone();

    update!(sdgs_goal {
        is_active: next_active,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "sdgs_goal.toggled",
        format!(
            "{} Tujuan SDGs: \"{title}\".",
            if next_active { "Menampilkan" } else { "Menyembunyikan" }
        ),
        Some(json!({ "id": gid, "is_active": next_active })),
    )
    .await;

    Ok(redirect!(index).with("status", "Status tampilan SDGs berhasil diperbarui."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut sdgs_goal: SdgsGoal,
    request: Request,
) -> laravel::Result<Redirect> {
    if sdgs_goal.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let gid = sdgs_goal.id;
    let title = sdgs_goal.title.clone();

    update!(sdgs_goal {
        is_active: false,
        deleted_at: Some(laravel::now()),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "sdgs_goal.deleted",
        format!("Menghapus (soft-delete) Tujuan SDGs: \"{title}\"."),
        Some(json!({ "id": gid })),
    )
    .await;

    Ok(redirect!(index).with("status", "Data SDGs berhasil dihapus."))
}

pub async fn toggle_collaboration(
    Authenticated(user): Authenticated<User>,
    request: Request,
) -> laravel::Result<Redirect> {
    let mut settings = SiteSetting::current_or_seed().await?;
    let next_val = !settings.show_sdgs_collaboration;

    update!(settings {
        show_sdgs_collaboration: next_val,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "sdgs_collaboration.toggled",
        format!(
            "{} program kolaborasi & tombol Hubungi Tim SDGs.",
            if next_val { "Mengaktifkan" } else { "Menonaktifkan" }
        ),
        Some(json!({ "show_sdgs_collaboration": next_val })),
    )
    .await;

    Ok(redirect!(index).with(
        "status",
        if next_val {
            "Program kolaborasi SDGs diaktifkan di halaman publik."
        } else {
            "Program kolaborasi SDGs dinonaktifkan (disembunyikan di halaman publik)."
        },
    ))
}

pub async fn store_partnership(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<SdgsPartnershipInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();

    let platform_type = normalize_platform(&form.platform_type);
    let partner_name = sanitize(&form.partner_name, 200);
    let role_label = sanitize(&form.role_label, 150);
    let program_focus = form
        .program_focus
        .as_deref()
        .map(|s| sanitize(s, 255))
        .filter(|s| !s.is_empty());
    let description = sanitize_body(&form.description);
    let accent_color = normalize_hex(&form.accent_color);
    let website_url = sanitize_url(form.website_url.as_deref());

    let created = create!(SdgsPartnership {
        platform_type: platform_type.to_owned(),
        partner_name: partner_name.clone(),
        role_label,
        program_focus,
        description,
        accent_color,
        website_url,
        sort_order: form.sort_order,
        is_active: form.is_active,
        created_by: Some(user.id),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "sdgs_partnership.created",
        format!("Menambahkan mitra/platform SDGs: \"{partner_name}\"."),
        Some(json!({ "id": created.id, "platform_type": platform_type })),
    )
    .await;

    Ok(redirect!(index).with("status", "Mitra kemitraan SDGs berhasil ditambahkan."))
}

pub async fn update_partnership(
    Authenticated(user): Authenticated<User>,
    mut sdgs_partnership: SdgsPartnership,
    req: ValidRequest<SdgsPartnershipInput>,
) -> laravel::Result<Redirect> {
    if sdgs_partnership.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let (form, request) = req.into_parts();
    let pid = sdgs_partnership.id;
    let platform_type = normalize_platform(&form.platform_type);
    let partner_name = sanitize(&form.partner_name, 200);
    let role_label = sanitize(&form.role_label, 150);
    let program_focus = form
        .program_focus
        .as_deref()
        .map(|s| sanitize(s, 255))
        .filter(|s| !s.is_empty());
    let description = sanitize_body(&form.description);
    let accent_color = normalize_hex(&form.accent_color);
    let website_url = sanitize_url(form.website_url.as_deref());

    update!(sdgs_partnership {
        platform_type: platform_type.to_owned(),
        partner_name: partner_name.clone(),
        role_label,
        program_focus,
        description,
        accent_color,
        website_url,
        sort_order: form.sort_order,
        is_active: form.is_active,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "sdgs_partnership.updated",
        format!("Memperbarui mitra/platform SDGs: \"{partner_name}\"."),
        Some(json!({ "id": pid })),
    )
    .await;

    Ok(redirect!(index).with("status", "Mitra kemitraan SDGs berhasil diperbarui."))
}

pub async fn toggle_partnership(
    Authenticated(user): Authenticated<User>,
    mut sdgs_partnership: SdgsPartnership,
    request: Request,
) -> laravel::Result<Redirect> {
    if sdgs_partnership.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let next_active = !sdgs_partnership.is_active;
    let pid = sdgs_partnership.id;
    let name = sdgs_partnership.partner_name.clone();

    update!(sdgs_partnership {
        is_active: next_active,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "sdgs_partnership.toggled",
        format!(
            "{} mitra SDGs: \"{name}\".",
            if next_active { "Menampilkan" } else { "Menyembunyikan" }
        ),
        Some(json!({ "id": pid, "is_active": next_active })),
    )
    .await;

    Ok(redirect!(index).with("status", "Status tampilan mitra SDGs diperbarui."))
}

pub async fn destroy_partnership(
    Authenticated(user): Authenticated<User>,
    mut sdgs_partnership: SdgsPartnership,
    request: Request,
) -> laravel::Result<Redirect> {
    if sdgs_partnership.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let pid = sdgs_partnership.id;
    let name = sdgs_partnership.partner_name.clone();

    update!(sdgs_partnership {
        is_active: false,
        deleted_at: Some(laravel::now()),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "sdgs_partnership.deleted",
        format!("Menghapus (soft-delete) mitra SDGs: \"{name}\"."),
        Some(json!({ "id": pid })),
    )
    .await;

    Ok(redirect!(index).with("status", "Mitra kemitraan SDGs berhasil dihapus."))
}

fn normalize_platform(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "pemerintah" => "pemerintah",
        "akademisi" => "akademisi",
        "usaha_csr" => "usaha_csr",
        "masyarakat" => "masyarakat",
        _ => "pemerintah",
    }
}

fn sanitize_url(raw: Option<&str>) -> Option<String> {
    let s = raw?.trim();
    if s.is_empty() {
        return None;
    }
    if s.starts_with("https://") || s.starts_with("http://") {
        Some(s.chars().take(300).collect())
    } else {
        None
    }
}

fn normalize_pillar(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "sosial" => "sosial",
        "ekonomi" => "ekonomi",
        "lingkungan" => "lingkungan",
        "hukum" => "hukum",
        _ => "sosial",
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
