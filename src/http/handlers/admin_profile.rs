use std::path::PathBuf;

use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use rand::Rng;
use serde::Serialize;
use serde_json::json;

use crate::models::{
    ActivityLog, AgencyProfile, AgencyTupoksi, ContactSetting, Employee, OrganizationNode,
    SiteSetting, User, VisionMission,
};

#[laravel::input]
#[derive(Serialize)]
pub struct LegalBasicItem {
    #[serde(default)]
    pub code: String,
    #[serde(default)]
    pub title: String,
}

#[laravel::input]
#[derive(Serialize)]
pub struct ScopePointItem {
    #[serde(default)]
    pub number: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub desc: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateAgencyProfileInput {
    #[validate(required, min_length(3), max_length(120))]
    pub hero_badge: String,
    #[validate(required, min_length(5), max_length(220))]
    pub hero_title: String,
    #[validate(required, min_length(10), max_length(800))]
    pub hero_subtitle: String,
    #[validate(required, min_length(5), max_length(240))]
    pub slogan: String,
    #[validate(required, min_length(3), max_length(120))]
    pub motto_label: String,
    #[validate(required, min_length(10), max_length(1000))]
    pub motto_description: String,
    #[validate(required, min_length(3), max_length(120))]
    pub history_label: String,
    #[validate(required, min_length(5), max_length(220))]
    pub history_title: String,
    #[validate(required, min_length(20), max_length(20000))]
    pub history_body: String,
    #[validate(required, min_length(3), max_length(140))]
    pub official_name: String,
    #[validate(required, min_length(3), max_length(160))]
    pub agency_type: String,
    #[validate(required, min_length(3), max_length(140))]
    pub latest_regulation: String,
    #[validate(required, min_length(3), max_length(180))]
    pub core_focus: String,
    #[validate(required, min_length(3), max_length(220))]
    pub office_address: String,
    #[validate(required, min_length(10), max_length(1000))]
    pub main_commitment: String,
    #[serde(default)]
    pub legal_basics: Vec<LegalBasicItem>,
    #[serde(default)]
    pub scope_points: Vec<ScopePointItem>,
}

pub async fn edit_bapperida() -> laravel::Result<Page> {
    let profile = AgencyProfile::current_or_seed().await?;
    let legal_basics: serde_json::Value =
        serde_json::from_str(&profile.legal_basics_json).unwrap_or_else(|_| json!([]));
    let scope_points: serde_json::Value =
        serde_json::from_str(&profile.scope_points_json).unwrap_or_else(|_| json!([]));

    Ok(inertia::render(
        "Admin/Profile/Bapperida",
        props! {
            profile => json!({
                "id": profile.id,
                "hero_badge": profile.hero_badge,
                "hero_title": profile.hero_title,
                "hero_subtitle": profile.hero_subtitle,
                "slogan": profile.slogan,
                "motto_label": profile.motto_label,
                "motto_description": profile.motto_description,
                "history_label": profile.history_label,
                "history_title": profile.history_title,
                "history_body": profile.history_body,
                "official_name": profile.official_name,
                "agency_type": profile.agency_type,
                "latest_regulation": profile.latest_regulation,
                "core_focus": profile.core_focus,
                "office_address": profile.office_address,
                "main_commitment": profile.main_commitment,
                "legal_basics": legal_basics,
                "scope_points": scope_points,
            }),
        },
    ))
}

pub async fn update_bapperida(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<UpdateAgencyProfileInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();
    let mut profile = AgencyProfile::current_or_seed().await?;

    let cleaned_legal: Vec<LegalBasicItem> = form
        .legal_basics
        .into_iter()
        .map(|item| LegalBasicItem {
            code: sanitize(&item.code, 80),
            title: sanitize(&item.title, 260),
        })
        .filter(|i| !i.code.is_empty() && !i.title.is_empty())
        .take(20)
        .collect();

    let cleaned_scopes: Vec<ScopePointItem> = form
        .scope_points
        .into_iter()
        .enumerate()
        .map(|(idx, item)| {
            let num = sanitize(&item.number, 10);
            ScopePointItem {
                number: if num.is_empty() {
                    format!("{:02}", idx + 1)
                } else {
                    num
                },
                title: sanitize(&item.title, 160),
                desc: sanitize(&item.desc, 600),
            }
        })
        .filter(|i| !i.title.is_empty())
        .take(20)
        .collect();

    let legal_json = serde_json::to_string(&cleaned_legal).unwrap_or_else(|_| "[]".to_owned());
    let scope_json = serde_json::to_string(&cleaned_scopes).unwrap_or_else(|_| "[]".to_owned());

    update!(profile {
        hero_badge: sanitize(&form.hero_badge, 120),
        hero_title: sanitize(&form.hero_title, 220),
        hero_subtitle: sanitize(&form.hero_subtitle, 800),
        slogan: sanitize(&form.slogan, 240),
        motto_label: sanitize(&form.motto_label, 120),
        motto_description: sanitize(&form.motto_description, 1000),
        history_label: sanitize(&form.history_label, 120),
        history_title: sanitize(&form.history_title, 220),
        history_body: sanitize_rich_html(&form.history_body),
        official_name: sanitize(&form.official_name, 140),
        agency_type: sanitize(&form.agency_type, 160),
        latest_regulation: sanitize(&form.latest_regulation, 140),
        core_focus: sanitize(&form.core_focus, 180),
        office_address: sanitize(&form.office_address, 220),
        main_commitment: sanitize(&form.main_commitment, 1000),
        legal_basics_json: legal_json,
        scope_points_json: scope_json,
        updated_by: Some(user.id),
    })
    .await?;

    let ip = Some(request.ip().to_string());
    let ua = request.header("user-agent").map(|s| {
        let st = s.to_owned();
        if st.len() > 500 { st[..500].to_owned() } else { st }
    });
    ActivityLog::record(
        "agency_profile.updated",
        "Memperbarui konten halaman Profil BAPPERIDA Kabupaten Pringsewu.".to_owned(),
        Some(user.id),
        ip,
        ua,
        Some(json!({
            "legal_basics_count": cleaned_legal.len(),
            "scope_points_count": cleaned_scopes.len(),
        })),
    )
    .await;

    Ok(redirect!(edit_bapperida).with("status", "Konten Profil BAPPERIDA berhasil diperbarui."))
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateVisionMissionInput {
    #[validate(required, min_length(3), max_length(160))]
    pub period_label: String,
    #[validate(required, min_length(5), max_length(220))]
    pub hero_title: String,
    #[validate(required, min_length(10), max_length(1000))]
    pub hero_subtitle: String,
    #[validate(required, min_length(3), max_length(160))]
    pub vision_headline: String,
    #[validate(required, min_length(3), max_length(220))]
    pub vision_acronym: String,
    #[validate(required, min_length(10), max_length(1000))]
    pub vision_description: String,
    #[serde(default)]
    pub vision_pillars: Vec<ScopePointItem>,
    #[validate(required, min_length(5), max_length(220))]
    pub mission_title: String,
    #[validate(required, min_length(3), max_length(120))]
    pub mission_period: String,
    #[validate(required, min_length(10), max_length(1000))]
    pub mission_intro: String,
    #[serde(default)]
    pub missions: Vec<ScopePointItem>,
    #[validate(required, min_length(5), max_length(220))]
    pub cta_title: String,
    #[validate(required, min_length(10), max_length(1000))]
    pub cta_description: String,
}

pub async fn edit_visi_misi() -> laravel::Result<Page> {
    let vm = VisionMission::current_or_seed().await?;
    let vision_pillars: serde_json::Value =
        serde_json::from_str(&vm.vision_pillars_json).unwrap_or_else(|_| json!([]));
    let missions: serde_json::Value =
        serde_json::from_str(&vm.missions_json).unwrap_or_else(|_| json!([]));

    Ok(inertia::render(
        "Admin/Profile/VisiMisi",
        props! {
            visionMission => json!({
                "id": vm.id,
                "period_label": vm.period_label,
                "hero_title": vm.hero_title,
                "hero_subtitle": vm.hero_subtitle,
                "vision_headline": vm.vision_headline,
                "vision_acronym": vm.vision_acronym,
                "vision_description": vm.vision_description,
                "vision_pillars": vision_pillars,
                "mission_title": vm.mission_title,
                "mission_period": vm.mission_period,
                "mission_intro": vm.mission_intro,
                "missions": missions,
                "cta_title": vm.cta_title,
                "cta_description": vm.cta_description,
            }),
        },
    ))
}

pub async fn update_visi_misi(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<UpdateVisionMissionInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();
    let mut vm = VisionMission::current_or_seed().await?;

    let cleaned_pillars: Vec<ScopePointItem> = form
        .vision_pillars
        .into_iter()
        .enumerate()
        .map(|(idx, item)| {
            let num = sanitize(&item.number, 10);
            ScopePointItem {
                number: if num.is_empty() {
                    format!("{:02}", idx + 1)
                } else {
                    num
                },
                title: sanitize(&item.title, 120),
                desc: sanitize(&item.desc, 600),
            }
        })
        .filter(|i| !i.title.is_empty())
        .take(20)
        .collect();

    let cleaned_missions: Vec<ScopePointItem> = form
        .missions
        .into_iter()
        .enumerate()
        .map(|(idx, item)| {
            let num = sanitize(&item.number, 10);
            ScopePointItem {
                number: if num.is_empty() {
                    format!("{:02}", idx + 1)
                } else {
                    num
                },
                title: sanitize(&item.title, 180),
                desc: sanitize(&item.desc, 700),
            }
        })
        .filter(|i| !i.title.is_empty())
        .take(20)
        .collect();

    let pillars_json = serde_json::to_string(&cleaned_pillars).unwrap_or_else(|_| "[]".to_owned());
    let missions_json =
        serde_json::to_string(&cleaned_missions).unwrap_or_else(|_| "[]".to_owned());

    update!(vm {
        period_label: sanitize(&form.period_label, 160),
        hero_title: sanitize(&form.hero_title, 220),
        hero_subtitle: sanitize(&form.hero_subtitle, 1000),
        vision_headline: sanitize(&form.vision_headline, 160),
        vision_acronym: sanitize(&form.vision_acronym, 220),
        vision_description: sanitize(&form.vision_description, 1000),
        vision_pillars_json: pillars_json,
        mission_title: sanitize(&form.mission_title, 220),
        mission_period: sanitize(&form.mission_period, 120),
        mission_intro: sanitize(&form.mission_intro, 1000),
        missions_json: missions_json,
        cta_title: sanitize(&form.cta_title, 220),
        cta_description: sanitize(&form.cta_description, 1000),
        updated_by: Some(user.id),
    })
    .await?;

    let ip = Some(request.ip().to_string());
    let ua = request.header("user-agent").map(|s| {
        let st = s.to_owned();
        if st.len() > 500 { st[..500].to_owned() } else { st }
    });
    ActivityLog::record(
        "vision_mission.updated",
        "Memperbarui konten halaman Visi & Misi Kabupaten Pringsewu.".to_owned(),
        Some(user.id),
        ip,
        ua,
        Some(json!({
            "pillars_count": cleaned_pillars.len(),
            "missions_count": cleaned_missions.len(),
        })),
    )
    .await;

    Ok(redirect!(edit_visi_misi).with("status", "Konten Visi & Misi berhasil diperbarui."))
}

// =========================================================================
// STRUKTUR ORGANISASI (SOTK DINAMIS)
// =========================================================================

#[laravel::input]
#[validate(authenticated)]
pub struct OrganizationNodeInput {
    #[serde(default)]
    pub employee_id: Option<String>,
    #[validate(required, min_length(2), max_length(40))]
    pub unit_code: String,
    #[validate(required, min_length(3), max_length(30))]
    pub level_type: String,
    #[validate(required, min_length(3), max_length(160))]
    pub position_title: String,
    #[serde(default)]
    pub full_unit_name: String,
    #[serde(default)]
    pub official_name: Option<String>,
    #[serde(default)]
    pub nip: Option<String>,
    #[serde(default)]
    pub is_functional: bool,
    #[serde(default)]
    pub has_functional_group: bool,
    #[serde(default)]
    pub sort_order: i32,
    #[serde(default)]
    pub is_active: bool,
}

pub async fn index_struktur() -> laravel::Result<Page> {
    OrganizationNode::sync_with_employees().await?;
    let nodes = OrganizationNode::query()
        .filter(OrganizationNode::deleted_at.is_null())
        .order_by(OrganizationNode::sort_order.asc())
        .order_by(OrganizationNode::created_at.asc())
        .get()
        .await?;

    let employees = Employee::query()
        .filter(Employee::deleted_at.is_null())
        .filter(Employee::is_active.eq(true))
        .order_by(Employee::sort_order.asc())
        .order_by(Employee::name.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "Admin/Profile/StrukturOrganisasi",
        props! {
            nodes,
            employees,
        },
    ))
}

async fn resolve_employee_by_id(raw_id: Option<&str>) -> laravel::Result<Option<Employee>> {
    let Some(id_str) = raw_id.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    let Ok(uid) = laravel::str::Uuid::parse_str(id_str) else {
        return Ok(None);
    };
    Employee::query()
        .filter(Employee::id.eq(uid) & Employee::deleted_at.is_null())
        .first()
        .await
}

pub async fn store_org_node(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<OrganizationNodeInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();
    let level_type = normalize_org_level(&form.level_type);
    let title = sanitize(&form.position_title, 160);

    let linked_emp = resolve_employee_by_id(form.employee_id.as_deref()).await?;
    let (employee_id, official_name, nip, rank_grade) = if let Some(emp) = linked_emp {
        (
            Some(emp.id),
            emp.name,
            emp.nip.unwrap_or_default(),
            Some(emp.rank_grade).filter(|s| !s.trim().is_empty()),
        )
    } else {
        let fallback_name = sanitize(form.official_name.as_deref().unwrap_or(""), 160);
        if fallback_name.len() < 2 {
            invalid!(employee_id => "Pilih pegawai dari Data Pokok Statistik Pegawai terlebih dahulu.");
        }
        (
            None,
            fallback_name,
            sanitize(form.nip.as_deref().unwrap_or(""), 40),
            None,
        )
    };

    let created = create!(OrganizationNode {
        employee_id,
        unit_code: sanitize(&form.unit_code, 40).to_ascii_uppercase(),
        level_type: level_type.to_owned(),
        position_title: title.clone(),
        full_unit_name: sanitize(&form.full_unit_name, 200),
        official_name: official_name.clone(),
        nip,
        rank_grade,
        is_functional: form.is_functional,
        has_functional_group: form.has_functional_group,
        sort_order: form.sort_order.clamp(0, 999),
        is_active: form.is_active,
        created_by: Some(user.id),
        updated_by: Some(user.id),
    })
    .await?;

    record_profile_log(
        &request,
        &user,
        "org_node.created",
        format!("Menambahkan posisi Struktur Organisasi \"{title}\" ({official_name})."),
        Some(json!({ "id": created.id, "level_type": level_type, "employee_id": employee_id })),
    )
    .await;

    Ok(redirect!(index_struktur).with("status", "Jabatan pada Struktur Organisasi berhasil ditambahkan."))
}

pub async fn update_org_node(
    Authenticated(user): Authenticated<User>,
    mut organization_node: OrganizationNode,
    req: ValidRequest<OrganizationNodeInput>,
) -> laravel::Result<Redirect> {
    if organization_node.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let (form, request) = req.into_parts();
    let id = organization_node.id;
    let level_type = normalize_org_level(&form.level_type);
    let title = sanitize(&form.position_title, 160);

    let linked_emp = resolve_employee_by_id(form.employee_id.as_deref()).await?;
    let (employee_id, official_name, nip, rank_grade) = if let Some(emp) = linked_emp {
        (
            Some(emp.id),
            emp.name,
            emp.nip.unwrap_or_default(),
            Some(emp.rank_grade).filter(|s| !s.trim().is_empty()),
        )
    } else {
        let fallback_name = sanitize(
            form.official_name
                .as_deref()
                .unwrap_or(&organization_node.official_name),
            160,
        );
        (
            organization_node.employee_id,
            fallback_name,
            sanitize(form.nip.as_deref().unwrap_or(&organization_node.nip), 40),
            organization_node.rank_grade.clone(),
        )
    };

    update!(organization_node {
        employee_id,
        unit_code: sanitize(&form.unit_code, 40).to_ascii_uppercase(),
        level_type: level_type.to_owned(),
        position_title: title.clone(),
        full_unit_name: sanitize(&form.full_unit_name, 200),
        official_name: official_name.clone(),
        nip,
        rank_grade,
        is_functional: form.is_functional,
        has_functional_group: form.has_functional_group,
        sort_order: form.sort_order.clamp(0, 999),
        is_active: form.is_active,
        updated_by: Some(user.id),
    })
    .await?;

    record_profile_log(
        &request,
        &user,
        "org_node.updated",
        format!("Memperbarui posisi Struktur Organisasi \"{title}\" ({official_name})."),
        Some(json!({ "id": id, "level_type": level_type, "employee_id": employee_id })),
    )
    .await;

    Ok(redirect!(index_struktur).with("status", "Data Struktur Organisasi berhasil diperbarui."))
}

pub async fn toggle_org_node(
    Authenticated(user): Authenticated<User>,
    mut organization_node: OrganizationNode,
    request: Request,
) -> laravel::Result<Redirect> {
    if organization_node.deleted_at.is_some() {
        laravel::abort!(404);
    }
    let id = organization_node.id;
    let next_state = !organization_node.is_active;
    let title = organization_node.position_title.clone();

    update!(organization_node {
        is_active: next_state,
        updated_by: Some(user.id),
    })
    .await?;

    record_profile_log(
        &request,
        &user,
        "org_node.toggled",
        format!(
            "{} posisi Struktur Organisasi \"{title}\".",
            if next_state { "Menampilkan" } else { "Menyembunyikan" }
        ),
        Some(json!({ "id": id, "is_active": next_state })),
    )
    .await;

    Ok(redirect!(index_struktur).with("status", "Status tampilan jabatan diperbarui."))
}

pub async fn destroy_org_node(
    Authenticated(user): Authenticated<User>,
    mut organization_node: OrganizationNode,
    request: Request,
) -> laravel::Result<Redirect> {
    if organization_node.deleted_at.is_some() {
        laravel::abort!(404);
    }
    let id = organization_node.id;
    let title = organization_node.position_title.clone();

    update!(organization_node {
        is_active: false,
        deleted_at: Some(laravel::now()),
        updated_by: Some(user.id),
    })
    .await?;

    record_profile_log(
        &request,
        &user,
        "org_node.deleted",
        format!("Menghapus (soft-delete) posisi Struktur Organisasi \"{title}\"."),
        Some(json!({ "id": id })),
    )
    .await;

    Ok(redirect!(index_struktur).with("status", "Posisi berhasil dihapus dari Struktur Organisasi."))
}

// =========================================================================
// TUGAS POKOK & FUNGSI (TUPOKSI DINAMIS)
// =========================================================================

#[laravel::input]
#[derive(Serialize)]
pub struct TupoksiFunctionItem {
    #[serde(default)]
    pub number: String,
    #[serde(default)]
    pub text: String,
}

#[laravel::input]
#[derive(Serialize)]
pub struct TupoksiUnitItem {
    #[serde(default)]
    pub code: String,
    #[serde(default)]
    pub unit: String,
    #[serde(default)]
    pub head: String,
    #[serde(default)]
    pub duties: Vec<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateTupoksiInput {
    #[validate(required, min_length(5), max_length(220))]
    pub hero_title: String,
    #[validate(required, min_length(10), max_length(1000))]
    pub hero_subtitle: String,
    #[validate(required, min_length(10), max_length(1500))]
    pub main_duty: String,
    #[validate(required, min_length(5), max_length(400))]
    pub legal_basis: String,
    #[serde(default)]
    pub official_functions: Vec<TupoksiFunctionItem>,
    #[serde(default)]
    pub unit_duties: Vec<TupoksiUnitItem>,
}

pub async fn edit_tupoksi() -> laravel::Result<Page> {
    let data = AgencyTupoksi::current_or_seed().await?;
    let official_functions: serde_json::Value =
        serde_json::from_str(&data.official_functions_json).unwrap_or_else(|_| json!([]));
    let unit_duties: serde_json::Value =
        serde_json::from_str(&data.unit_duties_json).unwrap_or_else(|_| json!([]));

    Ok(inertia::render(
        "Admin/Profile/Tupoksi",
        props! {
            tupoksi => json!({
                "id": data.id,
                "hero_title": data.hero_title,
                "hero_subtitle": data.hero_subtitle,
                "main_duty": data.main_duty,
                "legal_basis": data.legal_basis,
                "official_functions": official_functions,
                "unit_duties": unit_duties,
            }),
        },
    ))
}

pub async fn update_tupoksi(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<UpdateTupoksiInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();
    let mut data = AgencyTupoksi::current_or_seed().await?;

    let cleaned_fns: Vec<TupoksiFunctionItem> = form
        .official_functions
        .into_iter()
        .enumerate()
        .map(|(idx, f)| {
            let num = sanitize(&f.number, 10);
            TupoksiFunctionItem {
                number: if num.is_empty() {
                    format!("{:02}", idx + 1)
                } else {
                    num
                },
                text: sanitize(&f.text, 600),
            }
        })
        .filter(|f| !f.text.is_empty())
        .take(20)
        .collect();

    let cleaned_units: Vec<TupoksiUnitItem> = form
        .unit_duties
        .into_iter()
        .map(|u| TupoksiUnitItem {
            code: sanitize(&u.code, 40).to_ascii_uppercase(),
            unit: sanitize(&u.unit, 180),
            head: sanitize(&u.head, 500),
            duties: u
                .duties
                .into_iter()
                .map(|d| sanitize(&d, 400))
                .filter(|d| !d.is_empty())
                .take(20)
                .collect(),
        })
        .filter(|u| !u.unit.is_empty())
        .take(20)
        .collect();

    let fns_json = serde_json::to_string(&cleaned_fns).unwrap_or_else(|_| "[]".to_owned());
    let units_json = serde_json::to_string(&cleaned_units).unwrap_or_else(|_| "[]".to_owned());

    update!(data {
        hero_title: sanitize(&form.hero_title, 220),
        hero_subtitle: sanitize(&form.hero_subtitle, 1000),
        main_duty: sanitize(&form.main_duty, 1500),
        legal_basis: sanitize(&form.legal_basis, 400),
        official_functions_json: fns_json,
        unit_duties_json: units_json,
        updated_by: Some(user.id),
    })
    .await?;

    record_profile_log(
        &request,
        &user,
        "agency_tupoksi.updated",
        "Memperbarui konten halaman Tugas Pokok & Fungsi (TUPOKSI) BAPPERIDA.".to_owned(),
        Some(json!({
            "functions_count": cleaned_fns.len(),
            "units_count": cleaned_units.len(),
        })),
    )
    .await;

    Ok(redirect!(edit_tupoksi).with("status", "Konten Tugas Pokok & Fungsi (TUPOKSI) berhasil diperbarui."))
}

// =========================================================================
// PROFIL PEJABAT (TERSINKRON OTOMATIS DENGAN STRUKTUR ORGANISASI)
// =========================================================================

const MAX_PEJABAT_PHOTO_BYTES: u64 = 4 * 1024 * 1024;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateOfficialProfileInput {
    #[serde(default)]
    pub employee_id: Option<String>,
    #[serde(default)]
    pub official_name: Option<String>,
    #[serde(default)]
    pub nip: Option<String>,
    #[validate(required, min_length(3), max_length(160))]
    pub position_title: String,
    #[serde(default)]
    pub full_unit_name: Option<String>,
    #[serde(default)]
    pub rank_grade: Option<String>,
    #[serde(default)]
    pub role_category: Option<String>,
    #[serde(default)]
    pub scope_summary: Option<String>,
    #[serde(default)]
    pub education_lines: Option<String>,
    #[serde(default)]
    pub experience_lines: Option<String>,
    #[validate(image, max_kilobytes(4096))]
    pub photo_file: Option<UploadedFile>,
}

pub async fn index_pejabat() -> laravel::Result<Page> {
    OrganizationNode::sync_with_employees().await?;
    OrganizationNode::enrich_official_profiles_if_missing().await?;
    let raw_nodes = OrganizationNode::query()
        .filter(OrganizationNode::deleted_at.is_null())
        .order_by(OrganizationNode::sort_order.asc())
        .order_by(OrganizationNode::created_at.asc())
        .get()
        .await?;

    let employees = Employee::query()
        .filter(Employee::deleted_at.is_null())
        .filter(Employee::is_active.eq(true))
        .order_by(Employee::sort_order.asc())
        .order_by(Employee::name.asc())
        .get()
        .await?;

    let officials: Vec<serde_json::Value> = raw_nodes
        .iter()
        .map(|n| {
            let education: Vec<String> = n
                .education_json
                .as_deref()
                .and_then(|s| serde_json::from_str(s).ok())
                .unwrap_or_default();
            let experience: Vec<String> = n
                .experience_json
                .as_deref()
                .and_then(|s| serde_json::from_str(s).ok())
                .unwrap_or_default();

            json!({
                "id": n.id,
                "employee_id": n.employee_id,
                "unit_code": n.unit_code,
                "level_type": n.level_type,
                "position_title": n.position_title,
                "full_unit_name": n.full_unit_name,
                "official_name": n.official_name,
                "nip": n.nip,
                "photo_path": n.photo_path,
                "rank_grade": n.rank_grade,
                "role_category": n.role_category,
                "scope_summary": n.scope_summary,
                "education": education,
                "experience": experience,
                "is_active": n.is_active,
            })
        })
        .collect();

    Ok(inertia::render(
        "Admin/Profile/Pejabat",
        props! {
            officials,
            employees,
        },
    ))
}

pub async fn update_pejabat(
    Authenticated(user): Authenticated<User>,
    mut organization_node: OrganizationNode,
    req: ValidRequest<UpdateOfficialProfileInput>,
) -> laravel::Result<Redirect> {
    if organization_node.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let (form, request) = req.into_parts();
    let id = organization_node.id;

    let linked_emp = resolve_employee_by_id(form.employee_id.as_deref()).await?;
    let (employee_id, name, nip, rank_grade) = if let Some(emp) = linked_emp {
        (
            Some(emp.id),
            emp.name,
            emp.nip.unwrap_or_default(),
            Some(emp.rank_grade).filter(|s| !s.trim().is_empty()),
        )
    } else {
        let fallback_name = sanitize(
            form.official_name
                .as_deref()
                .unwrap_or(&organization_node.official_name),
            160,
        );
        let fallback_nip = sanitize(form.nip.as_deref().unwrap_or(&organization_node.nip), 40);
        let fallback_rank = form
            .rank_grade
            .as_deref()
            .map(|s| sanitize(s, 120))
            .filter(|s| !s.is_empty())
            .or_else(|| organization_node.rank_grade.clone());
        (
            organization_node.employee_id,
            fallback_name,
            fallback_nip,
            fallback_rank,
        )
    };

    let photo_path = match form.photo_file {
        Some(file) => Some(save_verified_pejabat_photo(file).await?),
        None => organization_node.photo_path.clone(),
    };

    let role_category = form
        .role_category
        .as_deref()
        .map(|s| sanitize(s, 120))
        .filter(|s| !s.is_empty());
    let scope_summary = form
        .scope_summary
        .as_deref()
        .map(|s| sanitize(s, 300))
        .filter(|s| !s.is_empty());

    let edu_list: Vec<String> = form
        .education_lines
        .as_deref()
        .unwrap_or("")
        .lines()
        .map(|l| sanitize(l, 220))
        .filter(|l| !l.is_empty())
        .take(15)
        .collect();
    let exp_list: Vec<String> = form
        .experience_lines
        .as_deref()
        .unwrap_or("")
        .lines()
        .map(|l| sanitize(l, 240))
        .filter(|l| !l.is_empty())
        .take(20)
        .collect();

    let edu_json = if edu_list.is_empty() {
        None
    } else {
        Some(serde_json::to_string(&edu_list).unwrap_or_else(|_| "[]".to_owned()))
    };
    let exp_json = if exp_list.is_empty() {
        None
    } else {
        Some(serde_json::to_string(&exp_list).unwrap_or_else(|_| "[]".to_owned()))
    };

    update!(organization_node {
        employee_id,
        official_name: name.clone(),
        nip,
        position_title: sanitize(&form.position_title, 160),
        full_unit_name: sanitize(form.full_unit_name.as_deref().unwrap_or(""), 200),
        photo_path,
        rank_grade,
        role_category,
        scope_summary,
        education_json: edu_json,
        experience_json: exp_json,
        updated_by: Some(user.id),
    })
    .await?;

    record_profile_log(
        &request,
        &user,
        "official_profile.updated",
        format!("Memperbarui profil & biodata pejabat \"{name}\"."),
        Some(json!({ "id": id, "employee_id": employee_id })),
    )
    .await;

    Ok(redirect!(index_pejabat).with("status", "Profil pejabat berhasil diperbarui dan tersinkron dengan Data Pokok Pegawai & Struktur Organisasi."))
}

async fn save_verified_pejabat_photo(file: UploadedFile) -> laravel::Result<String> {
    if file.size() == 0 || file.size() > MAX_PEJABAT_PHOTO_BYTES {
        invalid!(photo_file => "Ukuran foto pejabat maksimal 4 MB.");
    }
    let bytes = file.bytes().await?;
    let ext = if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
        "jpg"
    } else if bytes.len() >= 8 && bytes[..8] == [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A] {
        "png"
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        "webp"
    } else {
        invalid!(photo_file => "Format foto tidak valid. Gunakan JPG, PNG, atau WebP asli.");
    };

    let hex = generate_random_hex();
    let filename = format!("pejabat_{hex}.{ext}");
    let dir = PathBuf::from("public").join("uploads").join("pejabat");
    tokio::fs::create_dir_all(&dir).await?;
    tokio::fs::write(dir.join(&filename), &bytes).await?;
    Ok(format!("/uploads/pejabat/{filename}"))
}

fn generate_random_hex() -> String {
    let mut rng = rand::rng();
    let rnd: [u8; 12] = rng.random();
    rnd.iter().map(|b| format!("{b:02x}")).collect()
}

// =========================================================================
// STATISTIK PEGAWAI / DAFTAR NOMINATIF (DINAMIS 44+ PEGAWAI)
// =========================================================================

#[laravel::input]
#[validate(authenticated)]
pub struct EmployeeInput {
    #[serde(default)]
    pub sort_order: i32,
    #[validate(required, min_length(2), max_length(160))]
    pub name: String,
    #[serde(default)]
    pub nip: Option<String>,
    #[validate(required, min_length(1), max_length(80))]
    pub rank_grade: String,
    #[validate(required, min_length(2), max_length(160))]
    pub position: String,
    #[validate(required, min_length(3), max_length(40))]
    pub category: String,
    #[serde(default)]
    pub is_active: bool,
}

pub async fn index_employees() -> laravel::Result<Page> {
    OrganizationNode::sync_with_employees().await?;
    let employees = Employee::query()
        .filter(Employee::deleted_at.is_null())
        .order_by(Employee::sort_order.asc())
        .order_by(Employee::created_at.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "Admin/Profile/StatistikPegawai",
        props! {
            employees,
        },
    ))
}

pub async fn store_employee(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<EmployeeInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();
    let name = sanitize(&form.name, 160);
    let nip_clean = form
        .nip
        .as_deref()
        .map(|s| sanitize(s, 40))
        .filter(|s| !s.is_empty());
    let cat = normalize_emp_category(&form.category);

    let created = create!(Employee {
        sort_order: form.sort_order.clamp(0, 9999),
        name: name.clone(),
        nip: nip_clean,
        rank_grade: sanitize(&form.rank_grade, 80),
        position: sanitize(&form.position, 160),
        category: cat.to_owned(),
        is_active: form.is_active,
        created_by: Some(user.id),
        updated_by: Some(user.id),
    })
    .await?;

    record_profile_log(
        &request,
        &user,
        "employee.created",
        format!("Menambahkan data pegawai \"{name}\" ke daftar nominatif."),
        Some(json!({ "id": created.id, "category": cat })),
    )
    .await;

    Ok(redirect!(index_employees).with("status", "Data pegawai berhasil ditambahkan."))
}

pub async fn update_employee(
    Authenticated(user): Authenticated<User>,
    mut employee: Employee,
    req: ValidRequest<EmployeeInput>,
) -> laravel::Result<Redirect> {
    if employee.deleted_at.is_some() {
        laravel::abort!(404);
    }
    let (form, request) = req.into_parts();
    let id = employee.id;
    let name = sanitize(&form.name, 160);
    let nip_clean = form
        .nip
        .as_deref()
        .map(|s| sanitize(s, 40))
        .filter(|s| !s.is_empty());
    let cat = normalize_emp_category(&form.category);

    update!(employee {
        sort_order: form.sort_order.clamp(0, 9999),
        name: name.clone(),
        nip: nip_clean,
        rank_grade: sanitize(&form.rank_grade, 80),
        position: sanitize(&form.position, 160),
        category: cat.to_owned(),
        is_active: form.is_active,
        updated_by: Some(user.id),
    })
    .await?;

    // Sinkronkan perubahan identitas pokok pegawai ke Profil Pejabat & Struktur Organisasi
    OrganizationNode::sync_from_employee(&employee, Some(user.id)).await?;

    record_profile_log(
        &request,
        &user,
        "employee.updated",
        format!("Memperbarui data pokok pegawai \"{name}\" (tersinkron ke Pejabat & SOTK)."),
        Some(json!({ "id": id, "category": cat })),
    )
    .await;

    Ok(redirect!(index_employees).with("status", "Data pokok pegawai berhasil diperbarui dan otomatis tersinkron ke Profil Pejabat & Struktur Organisasi."))
}

pub async fn toggle_employee(
    Authenticated(user): Authenticated<User>,
    mut employee: Employee,
    request: Request,
) -> laravel::Result<Redirect> {
    if employee.deleted_at.is_some() {
        laravel::abort!(404);
    }
    let id = employee.id;
    let next = !employee.is_active;
    let name = employee.name.clone();

    update!(employee {
        is_active: next,
        updated_by: Some(user.id),
    })
    .await?;

    record_profile_log(
        &request,
        &user,
        "employee.toggled",
        format!(
            "{} pegawai \"{name}\" pada statistik publik.",
            if next { "Mengaktifkan" } else { "Menyembunyikan" }
        ),
        Some(json!({ "id": id, "is_active": next })),
    )
    .await;

    Ok(redirect!(index_employees).with("status", "Status tampilan pegawai diperbarui."))
}

pub async fn destroy_employee(
    Authenticated(user): Authenticated<User>,
    mut employee: Employee,
    request: Request,
) -> laravel::Result<Redirect> {
    if employee.deleted_at.is_some() {
        laravel::abort!(404);
    }
    let id = employee.id;
    let name = employee.name.clone();

    update!(employee {
        is_active: false,
        deleted_at: Some(laravel::now()),
        updated_by: Some(user.id),
    })
    .await?;

    record_profile_log(
        &request,
        &user,
        "employee.deleted",
        format!("Menghapus (soft-delete) data pegawai \"{name}\"."),
        Some(json!({ "id": id })),
    )
    .await;

    Ok(redirect!(index_employees).with("status", "Data pegawai berhasil dihapus."))
}

fn normalize_emp_category(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "struktural" => "Struktural",
        "fungsional" => "Fungsional",
        _ => "Pelaksana/PPPK",
    }
}

// =========================================================================
// KONTAK KAMI & PETA LOKASI (DINAMIS)
// =========================================================================

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateContactSettingInput {
    #[validate(required, min_length(3), max_length(200))]
    pub hero_title: String,
    #[validate(required, min_length(10), max_length(1000))]
    pub hero_subtitle: String,
    #[validate(required, min_length(5), max_length(800))]
    pub office_address: String,
    #[validate(required, min_length(5), max_length(600))]
    pub office_hours: String,
    #[validate(required, min_length(3), max_length(80))]
    pub office_phone: String,
    #[serde(default)]
    pub call_center: String,
    #[validate(required, min_length(5), max_length(160))]
    pub office_email: String,
    #[serde(default)]
    pub website_url: String,
    #[serde(default)]
    pub instagram_handle: String,
    #[serde(default)]
    pub instagram_url: String,
    #[serde(default)]
    pub instagram_desc: String,
    #[serde(default)]
    pub youtube_handle: String,
    #[serde(default)]
    pub youtube_url: String,
    #[serde(default)]
    pub youtube_desc: String,
    #[serde(default)]
    pub maps_embed_url: String,
    #[serde(default)]
    pub maps_direct_url: String,
    #[serde(default)]
    pub lapor_url: String,
    #[serde(default)]
    pub show_instagram: bool,
    #[serde(default)]
    pub show_youtube: bool,
    #[serde(default)]
    pub facebook_url: Option<String>,
    #[serde(default)]
    pub show_facebook: bool,
    #[serde(default)]
    pub tiktok_url: Option<String>,
    #[serde(default)]
    pub show_tiktok: bool,
}

pub async fn edit_kontak() -> laravel::Result<Page> {
    let contact = ContactSetting::current_or_seed().await?;
    let site = SiteSetting::current_or_seed().await?;
    let social_sync = json!({
        "show_instagram": site.show_instagram,
        "show_youtube": site.show_youtube,
        "facebook_url": site.facebook_url.unwrap_or_default(),
        "show_facebook": site.show_facebook,
        "tiktok_url": site.tiktok_url.unwrap_or_default(),
        "show_tiktok": site.show_tiktok,
    });
    Ok(inertia::render(
        "Admin/Profile/Kontak",
        props! {
            contact,
            social_sync,
        },
    ))
}

pub async fn update_kontak(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<UpdateContactSettingInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();
    let mut contact = ContactSetting::current_or_seed().await?;
    let mut site = SiteSetting::current_or_seed().await?;

    let clean_phone = sanitize(&form.office_phone, 80);
    let clean_email = sanitize(&form.office_email, 160);
    let clean_ig_url = sanitize_url(&form.instagram_url, "https://www.instagram.com/bapperidapsw");
    let clean_yt_url = sanitize_url(&form.youtube_url, "https://www.youtube.com/@swarabapperida");
    let clean_fb_url = form
        .facebook_url
        .as_deref()
        .map(str::trim)
        .filter(|s| s.starts_with("https://") || s.starts_with("http://"))
        .map(|s| s.chars().take(500).collect::<String>());
    let clean_tt_url = form
        .tiktok_url
        .as_deref()
        .map(str::trim)
        .filter(|s| s.starts_with("https://") || s.starts_with("http://"))
        .map(|s| s.chars().take(500).collect::<String>());

    update!(contact {
        hero_title: sanitize(&form.hero_title, 200),
        hero_subtitle: sanitize(&form.hero_subtitle, 1000),
        office_address: sanitize_multiline(&form.office_address, 800),
        office_hours: sanitize_multiline(&form.office_hours, 600),
        office_phone: clean_phone.clone(),
        call_center: sanitize(&form.call_center, 40),
        office_email: clean_email.clone(),
        website_url: sanitize_url(&form.website_url, "https://bapperida.pringsewukab.go.id"),
        instagram_handle: sanitize(&form.instagram_handle, 80),
        instagram_url: clean_ig_url.clone(),
        instagram_desc: sanitize(&form.instagram_desc, 500),
        youtube_handle: sanitize(&form.youtube_handle, 80),
        youtube_url: clean_yt_url.clone(),
        youtube_desc: sanitize(&form.youtube_desc, 500),
        maps_embed_url: sanitize_url(
            &form.maps_embed_url,
            "https://maps.google.com/maps?q=-5.3453305,105.0045756&hl=id&z=17&output=embed",
        ),
        maps_direct_url: sanitize_url(
            &form.maps_direct_url,
            "https://maps.app.goo.gl/dRhFrkzwfKyPEmFA7",
        ),
        lapor_url: sanitize_url(&form.lapor_url, "https://www.lapor.go.id"),
        updated_by: Some(user.id),
    })
    .await?;

    // Sinkronisasi otomatis ke site_settings (Topbar & Footer global)
    update!(site {
        office_phone: Some(clean_phone),
        office_email: Some(clean_email),
        instagram_url: Some(clean_ig_url),
        show_instagram: form.show_instagram,
        youtube_url: Some(clean_yt_url),
        show_youtube: form.show_youtube,
        facebook_url: clean_fb_url,
        show_facebook: form.show_facebook,
        tiktok_url: clean_tt_url,
        show_tiktok: form.show_tiktok,
        updated_by: Some(user.id),
    })
    .await?;

    record_profile_log(
        &request,
        &user,
        "contact_setting.updated",
        "Memperbarui Pusat Kontak, Alamat, Media Sosial & Peta Lokasi (tersinkron ke Topbar, Footer & Halaman Kontak)."
            .to_owned(),
        None,
    )
    .await;

    Ok(redirect!(edit_kontak).with(
        "status",
        "Pusat Kontak & Media Sosial disimpan dan otomatis tersinkron ke seluruh website.",
    ))
}

fn sanitize_multiline(raw: &str, max_len: usize) -> String {
    raw.replace('\0', "")
        .replace('<', "")
        .replace('>', "")
        .trim()
        .chars()
        .take(max_len)
        .collect()
}

fn sanitize_url(raw: &str, fallback: &str) -> String {
    let s = raw.trim();
    if s.starts_with("https://") || s.starts_with("http://") {
        s.chars().take(500).collect()
    } else {
        fallback.to_owned()
    }
}

fn normalize_org_level(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "kaban" => "kaban",
        "sekretaris" => "sekretaris",
        "sekretariat_unit" => "sekretariat_unit",
        _ => "bidang",
    }
}

async fn record_profile_log(
    request: &Request,
    user: &User,
    action: &str,
    description: String,
    properties: Option<serde_json::Value>,
) {
    let ip = Some(request.ip().to_string());
    let ua = request.header("user-agent").map(|s| {
        let st = s.to_owned();
        if st.len() > 500 { st[..500].to_owned() } else { st }
    });
    ActivityLog::record(action, description, Some(user.id), ip, ua, properties).await;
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
