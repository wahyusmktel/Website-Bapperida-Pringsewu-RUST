use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use serde_json::json;

use crate::http::handlers::public_musrenbang::is_musrenbang_window_open;
use crate::models::{ActivityLog, MusrenbangProposal, NewsArticle, SiteSetting, SppgAudit, User};

#[laravel::auth::page(home)]
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let current_user = json!({
        "id": user.id,
        "name": user.name,
        "email": user.email,
        "role": user.role,
        "district_name": user.district_name,
        "village_name": user.village_name,
        "last_login_at": user.last_login_at,
        "last_login_ip": user.last_login_ip,
    });

    // Dashboard khusus untuk Pengelola SPPG MBG (halaman ringkasan tersendiri, bukan redirect langsung)
    if user.role == "pengelola_sppg" {
        SppgAudit::seed_defaults_if_empty().await?;
        let all = SppgAudit::query()
            .filter(SppgAudit::deleted_at.is_null())
            .order_by(SppgAudit::updated_at.desc())
            .get()
            .await?;

        let my_dist = user.district_name.as_deref().unwrap_or("").trim().to_ascii_lowercase();
        let scoped: Vec<SppgAudit> = all
            .into_iter()
            .filter(|a| {
                a.owner_user_id == Some(user.id)
                    || a.created_by == Some(user.id)
                    || (!my_dist.is_empty()
                        && a.district_name.trim().to_ascii_lowercase() == my_dist
                        && a.owner_user_id.is_none()
                        && a.workflow_status == "self_assessment_submitted")
            })
            .collect();

        let total = scoped.len();
        let menunggu_kecamatan = scoped.iter().filter(|a| a.workflow_status == "self_assessment_submitted").count();
        let menunggu_kabupaten = scoped.iter().filter(|a| a.workflow_status == "kecamatan_verified").count();
        let perlu_revisi = scoped
            .iter()
            .filter(|a| a.workflow_status == "kecamatan_revision" || a.workflow_status == "kabupaten_revision")
            .count();
        let terbit_publik = scoped.iter().filter(|a| a.workflow_status == "published").count();
        let avg_score: f64 = if total > 0 {
            scoped.iter().map(|a| a.total_score).sum::<f64>() / (total as f64)
        } else {
            0.0
        };
        let recent_audits: Vec<serde_json::Value> = scoped
            .into_iter()
            .take(5)
            .map(|a| {
                json!({
                    "id": a.id,
                    "sppg_name": a.sppg_name,
                    "sppg_id_code": a.sppg_id_code,
                    "district_name": a.district_name,
                    "village_name": a.village_name,
                    "inspection_date": a.inspection_date,
                    "total_score": a.total_score,
                    "grade": a.grade,
                    "recommendation": a.recommendation,
                    "workflow_status": a.workflow_status,
                    "kecamatan_notes": a.kecamatan_notes,
                    "kabupaten_notes": a.kabupaten_notes,
                })
            })
            .collect();

        return Ok(inertia::render(
            "Admin/SppgDashboard",
            props! {
                currentUser => current_user,
                sppgStats => json!({
                    "total": total,
                    "menunggu_kecamatan": menunggu_kecamatan,
                    "menunggu_kabupaten": menunggu_kabupaten,
                    "perlu_revisi": perlu_revisi,
                    "terbit_publik": terbit_publik,
                    "avg_score": (avg_score * 100.0).round() / 100.0,
                }),
                recentAudits => recent_audits,
            },
        ));
    }

    // Dashboard khusus untuk Admin Pekon & Admin Kecamatan (terisolasi dari CMS Super Admin)
    if user.role == "admin_pekon" || user.role == "admin_kecamatan" {
        MusrenbangProposal::seed_defaults_if_empty().await?;
        let settings = SiteSetting::current_or_seed().await?;
        let is_open = is_musrenbang_window_open(&settings);

        let all_proposals = MusrenbangProposal::query()
            .filter(MusrenbangProposal::deleted_at.is_null())
            .order_by(MusrenbangProposal::created_at.desc())
            .get()
            .await?;

        let scoped: Vec<MusrenbangProposal> = if user.role == "admin_kecamatan" {
            let my_dist = user
                .district_name
                .as_deref()
                .unwrap_or("")
                .trim()
                .to_ascii_lowercase();
            all_proposals
                .into_iter()
                .filter(|p| p.district_name.trim().to_ascii_lowercase() == my_dist)
                .collect()
        } else {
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
            all_proposals
                .into_iter()
                .filter(|p| {
                    let pd = p.district_name.trim().to_ascii_lowercase();
                    let pv = p.village_name.trim().to_ascii_lowercase();
                    pd == my_dist && (pv == my_vil || pv.ends_with(&my_vil))
                })
                .collect()
        };

        let total = scoped.len();
        let menunggu = scoped.iter().filter(|p| p.status == "diajukan").count();
        let lolos_kecamatan = scoped
            .iter()
            .filter(|p| p.status == "verifikasi_kecamatan")
            .count();
        let forum_opd = scoped.iter().filter(|p| p.status == "forum_opd").count();
        let diakomodir = scoped.iter().filter(|p| p.status == "diakomodir").count();
        let ditangguhkan = scoped.iter().filter(|p| p.status == "ditangguhkan").count();
        let total_budget: i64 = scoped.iter().map(|p| p.estimated_budget).sum();
        let recent_proposals: Vec<MusrenbangProposal> = scoped.into_iter().take(6).collect();

        return Ok(inertia::render(
            "Admin/MusrenbangDashboard",
            props! {
                currentUser => current_user,
                musrenbangStats => json!({
                    "total": total,
                    "menunggu": menunggu,
                    "lolos_kecamatan": lolos_kecamatan,
                    "forum_opd": forum_opd,
                    "diakomodir": diakomodir,
                    "ditangguhkan": ditangguhkan,
                    "total_budget": total_budget,
                }),
                musrenbangWindow => json!({
                    "is_open": is_open,
                    "manual_enabled": settings.show_musrenbang_submission,
                    "planning_year": settings.musrenbang_planning_year,
                    "open_at": settings.musrenbang_open_at,
                    "close_at": settings.musrenbang_close_at,
                }),
                recentProposals => recent_proposals,
            },
        ));
    }

    let total_users = User::query().count().await?;
    let total_logs = ActivityLog::query().count().await?;
    let total_news = NewsArticle::query()
        .filter(NewsArticle::deleted_at.is_null() & NewsArticle::is_published.eq(true))
        .count()
        .await?;

    let recent_logs = ActivityLog::query()
        .order_by(ActivityLog::created_at.desc())
        .limit(8)
        .get()
        .await?;

    let stats = json!({
        "total_users": total_users,
        "total_logs": total_logs,
        "total_documents": 0,
        "total_news": total_news,
    });

    Ok(inertia::render(
        "Admin/Dashboard",
        props! {
            currentUser => current_user,
            stats,
            recentLogs => recent_logs,
        },
    ))
}
