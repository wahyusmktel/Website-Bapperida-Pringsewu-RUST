use laravel::inertia::{self, Page, props};
use serde_json::json;

use crate::models::{
    AgencyProfile, AgencyTupoksi, ContactSetting, Employee, OrganizationNode, VisionMission,
};

pub async fn bapperida() -> laravel::Result<Page> {
    let profile = AgencyProfile::current_or_seed().await?;
    let legal_basics: serde_json::Value =
        serde_json::from_str(&profile.legal_basics_json).unwrap_or_else(|_| json!([]));
    let scope_points: serde_json::Value =
        serde_json::from_str(&profile.scope_points_json).unwrap_or_else(|_| json!([]));

    Ok(inertia::render(
        "Public/ProfileBapperida",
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
                "updated_at": profile.updated_at,
            }),
        },
    ))
}

pub async fn visi_misi() -> laravel::Result<Page> {
    let vm = VisionMission::current_or_seed().await?;
    let vision_pillars: serde_json::Value =
        serde_json::from_str(&vm.vision_pillars_json).unwrap_or_else(|_| json!([]));
    let missions: serde_json::Value =
        serde_json::from_str(&vm.missions_json).unwrap_or_else(|_| json!([]));

    Ok(inertia::render(
        "Public/ProfileVisiMisi",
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
                "updated_at": vm.updated_at,
            }),
        },
    ))
}

pub async fn struktur_organisasi() -> laravel::Result<Page> {
    OrganizationNode::sync_with_employees().await?;
    let nodes = OrganizationNode::query()
        .filter(OrganizationNode::deleted_at.is_null() & OrganizationNode::is_active.eq(true))
        .order_by(OrganizationNode::sort_order.asc())
        .order_by(OrganizationNode::created_at.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "Public/ProfileStrukturOrganisasi",
        props! {
            nodes,
        },
    ))
}

pub async fn tupoksi() -> laravel::Result<Page> {
    let data = AgencyTupoksi::current_or_seed().await?;
    let official_functions: serde_json::Value =
        serde_json::from_str(&data.official_functions_json).unwrap_or_else(|_| json!([]));
    let unit_duties: serde_json::Value =
        serde_json::from_str(&data.unit_duties_json).unwrap_or_else(|_| json!([]));

    Ok(inertia::render(
        "Public/ProfileTupoksi",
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

pub async fn pejabat() -> laravel::Result<Page> {
    OrganizationNode::sync_with_employees().await?;
    OrganizationNode::enrich_official_profiles_if_missing().await?;
    let raw_nodes = OrganizationNode::query()
        .filter(OrganizationNode::deleted_at.is_null() & OrganizationNode::is_active.eq(true))
        .order_by(OrganizationNode::sort_order.asc())
        .order_by(OrganizationNode::created_at.asc())
        .get()
        .await?;

    let officials: Vec<serde_json::Value> = raw_nodes
        .iter()
        .map(|n| {
            let education: serde_json::Value = n
                .education_json
                .as_deref()
                .and_then(|s| serde_json::from_str(s).ok())
                .unwrap_or_else(|| json!([]));
            let experience: serde_json::Value = n
                .experience_json
                .as_deref()
                .and_then(|s| serde_json::from_str(s).ok())
                .unwrap_or_else(|| json!([]));

            json!({
                "id": n.id,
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
                "is_functional": n.is_functional,
            })
        })
        .collect();

    Ok(inertia::render(
        "Public/ProfilePejabat",
        props! {
            officials,
        },
    ))
}

pub async fn statistik_pegawai() -> laravel::Result<Page> {
    OrganizationNode::sync_with_employees().await?;
    let employees = Employee::query()
        .filter(Employee::deleted_at.is_null() & Employee::is_active.eq(true))
        .order_by(Employee::sort_order.asc())
        .order_by(Employee::created_at.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "Public/ProfileStatistikPegawai",
        props! {
            employees,
        },
    ))
}

pub async fn kontak() -> laravel::Result<Page> {
    let contact = ContactSetting::current_or_seed().await?;
    Ok(inertia::render(
        "Public/ProfileKontak",
        props! {
            contact,
        },
    ))
}
