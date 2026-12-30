use std::path::PathBuf;

use laravel::auth::Authenticated;
use laravel::http::{Response, UploadedFile, header};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use rand::Rng;
use serde_json::json;

use crate::http::handlers::admin_users::seed_demo_musrenbang_accounts_if_missing;
use crate::models::{
    ActivityLog, SiteSetting, SppgAudit, SppgIndicators, User, calculate_bgn_scores,
};
use crate::services::security;

#[laravel::input]
#[validate(authenticated)]
pub struct SppgSettingsInput {
    #[serde(default)]
    pub allow_kecamatan_edit: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SppgAuditInput {
    #[validate(required, min_length(3), max_length(180))]
    pub sppg_name: String,
    #[validate(required, min_length(4), max_length(24))]
    pub sppg_id_code: String,
    #[serde(default)]
    pub sppg_type: String,
    #[validate(required, min_length(2), max_length(100))]
    pub district_name: String,
    #[validate(required, min_length(2), max_length(120))]
    pub village_name: String,
    #[serde(default)]
    pub address: String,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    #[serde(default)]
    pub inspection_date: String,
    #[serde(default)]
    pub inspector_name: String,
    #[serde(default)]
    pub beneficiary_count: i32,
    #[serde(default)]
    pub recommendation_reason: String,
    /// JSON string terstruktur dari 14 indikator resmi BGN
    #[validate(required, min_length(2), max_length(24000))]
    pub indicators_json: String,
    /// Khusus Tim Kabupaten (Super Admin): langsung terbitkan ke publik saat audit langsung di lapangan
    #[serde(default)]
    pub publish_immediately: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UploadSppgEvidenceInput {
    #[validate(required, image, max_kilobytes(4096))]
    pub photo_file: UploadedFile,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SppgVerifyInput {
    /// "approve" atau "revise"
    #[validate(required, min_length(4), max_length(20))]
    pub decision: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub satgas_leader_name: String,
}

// ============================================================================
// 1. PUBLIC SPPG DIRECTORY & REAL-TIME SPATIAL MAP (/audit-sppg)
// ============================================================================
pub async fn public_index() -> laravel::Result<Page> {
    SppgAudit::seed_defaults_if_empty().await?;

    let published = SppgAudit::query()
        .filter(
            SppgAudit::deleted_at.is_null()
                & SppgAudit::workflow_status.eq("published")
                & SppgAudit::is_latest.eq(true),
        )
        .order_by(SppgAudit::total_score.desc())
        .order_by(SppgAudit::created_at.desc())
        .get()
        .await?;

    let total_published = published.len();
    let total_pm: i64 = published.iter().map(|a| i64::from(a.beneficiary_count)).sum();
    let grade_a = published.iter().filter(|a| a.grade == "Grade A").count();
    let grade_b = published.iter().filter(|a| a.grade == "Grade B").count();
    let grade_d = published.iter().filter(|a| a.grade == "Grade D").count();
    let avg_score = if total_published > 0 {
        ((published.iter().map(|a| a.total_score).sum::<f64>() / total_published as f64) * 10.0)
            .round()
            / 10.0
    } else {
        0.0
    };

    let items: Vec<serde_json::Value> = published.iter().map(serialize_audit_item).collect();

    Ok(inertia::render(
        "Public/SppgAudit/Index",
        props! {
            audits => items,
            summary => json!({
                "total_published": total_published,
                "total_pm": total_pm,
                "grade_a": grade_a,
                "grade_b": grade_b,
                "grade_d": grade_d,
                "avg_score": avg_score,
            }),
        },
    ))
}

// ============================================================================
// 2. ADMIN WORKSPACE (SUPER ADMIN, ADMIN KECAMATAN, PENGELOLA SPPG)
// ============================================================================
pub async fn admin_index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    if !matches!(
        user.role.as_str(),
        "super_admin" | "admin_kecamatan" | "pengelola_sppg"
    ) {
        laravel::abort!(403);
    }

    let _ = seed_demo_musrenbang_accounts_if_missing().await;
    SppgAudit::seed_defaults_if_empty().await?;

    let all = SppgAudit::query()
        .filter(SppgAudit::deleted_at.is_null())
        .order_by(SppgAudit::updated_at.desc())
        .get()
        .await?;

    // Strict RBAC Data Scoping
    let scoped: Vec<SppgAudit> = match user.role.as_str() {
        "super_admin" => all,
        "admin_kecamatan" => {
            let my_dist = user.district_name.as_deref().unwrap_or("").to_lowercase();
            all.into_iter()
                .filter(|a| a.district_name.to_lowercase() == my_dist)
                .collect()
        }
        "pengelola_sppg" => all
            .into_iter()
            .filter(|a| pengelola_can_access(&user, a))
            .collect(),
        _ => Vec::new(),
    };

    let stats = json!({
        "total": scoped.len(),
        "waiting_kecamatan": scoped.iter().filter(|a| a.workflow_status == "self_assessment_submitted").count(),
        "waiting_kabupaten": scoped.iter().filter(|a| a.workflow_status == "kecamatan_verified").count(),
        "revision": scoped.iter().filter(|a| a.workflow_status == "kecamatan_revision" || a.workflow_status == "kabupaten_revision").count(),
        "published": scoped.iter().filter(|a| a.workflow_status == "published").count(),
        "grade_a": scoped.iter().filter(|a| a.grade == "Grade A").count(),
    });

    let items: Vec<serde_json::Value> = scoped.iter().map(serialize_audit_item).collect();
    let settings = SiteSetting::current_or_seed().await?;

    Ok(inertia::render(
        "Admin/SppgAudit/Index",
        props! {
            audits => items,
            stats,
            userRole => user.role,
            userDistrict => user.district_name,
            userVillage => user.village_name,
            userName => user.name,
            allowKecamatanEdit => settings.sppg_allow_kecamatan_edit,
        },
    ))
}

pub async fn update_settings(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<SppgSettingsInput>,
) -> laravel::Result<Redirect> {
    if user.role != "super_admin" {
        laravel::abort!(403);
    }

    let (form, request) = req.into_parts();
    let mut settings = SiteSetting::current_or_seed().await?;
    update!(settings {
        sppg_allow_kecamatan_edit: form.allow_kecamatan_edit,
        updated_by: Some(user.id),
    })
    .await?;

    let ip = Some(request.ip().to_string());
    let ua = request.header("user-agent").map(|s| s.chars().take(500).collect());
    ActivityLog::record(
        "sppg_audit.settings_updated",
        format!(
            "Super Admin {} {} izin Edit Data Self-Asesmen SPPG untuk role Admin Kecamatan.",
            user.name,
            if form.allow_kecamatan_edit { "mengaktifkan" } else { "menonaktifkan" }
        ),
        Some(user.id),
        ip,
        ua,
        Some(json!({ "sppg_allow_kecamatan_edit": form.allow_kecamatan_edit })),
    )
    .await;

    let msg = if form.allow_kecamatan_edit {
        "Izin Edit Data Self-Asesmen SPPG untuk Admin Kecamatan telah DIAKTIFKAN."
    } else {
        "Izin Edit Data Self-Asesmen SPPG untuk Admin Kecamatan telah DINONAKTIFKAN (Read-Only)."
    };

    Ok(redirect!(admin_index).with("status", msg))
}

// ============================================================================
// 3. STORE NEW SELF-ASSESSMENT OR DIRECT FIELD AUDIT (WAF PROTECTED)
// ============================================================================
pub async fn store(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<SppgAuditInput>,
) -> laravel::Result<Redirect> {
    if !matches!(
        user.role.as_str(),
        "super_admin" | "admin_kecamatan" | "pengelola_sppg"
    ) {
        laravel::abort!(403);
    }

    let (form, request) = req.into_parts();

    // Active WAF Check pada semua input teks
    for val in [
        form.sppg_name.as_str(),
        form.sppg_id_code.as_str(),
        form.district_name.as_str(),
        form.village_name.as_str(),
        form.address.as_str(),
        form.inspector_name.as_str(),
        form.recommendation_reason.as_str(),
        form.indicators_json.as_str(),
    ] {
        if let Some(attack) = security::detect_malicious_payload(val) {
            security::record_blocked_attack(&request, "audit_sppg_mbg", attack, val).await;
            invalid!(sppg_name => "Input ditolak oleh sistem keamanan karena mengandung pola skrip atau karakter berbahaya.");
        }
    }

    let mut indicators: SppgIndicators = serde_json::from_str(&form.indicators_json)
        .unwrap_or_default();
    if let Err(reason) = sanitize_and_guard_indicators(&mut indicators, &request).await {
        invalid!(sppg_name => reason);
    }

    let district_name = match user.role.as_str() {
        "admin_kecamatan" | "pengelola_sppg" => user
            .district_name
            .clone()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| security::strict_sanitize_plain(&form.district_name, 100)),
        _ => security::strict_sanitize_plain(&form.district_name, 100),
    };

    let pm = form.beneficiary_count.clamp(1, 50000);
    let scores = calculate_bgn_scores(&indicators, pm);
    let clean_ind_json = serde_json::to_string(&indicators).unwrap_or_else(|_| "{}".to_owned());

    let today: String = laravel::now().to_string().chars().take(10).collect();
    let (mode, wf_status, kec_ver, kec_at, kab_ver, kab_at, satgas_leader) = match user.role.as_str() {
        "pengelola_sppg" => ("self_assessment", "self_assessment_submitted", None, None, None, None, None),
        "admin_kecamatan" => (
            "kecamatan_direct_audit",
            "kecamatan_verified",
            Some(user.name.clone()),
            Some(today.clone()),
            None,
            None,
            None,
        ),
        _ => {
            if form.publish_immediately {
                (
                    "kabupaten_direct_audit",
                    "published",
                    Some(format!("Audit Langsung Tim Kabupaten ({})", user.name)),
                    Some(today.clone()),
                    Some(user.name.clone()),
                    Some(today.clone()),
                    Some("Ketua Satgas Percepatan MBG Kab. Pringsewu".to_owned()),
                )
            } else {
                (
                    "kabupaten_direct_audit",
                    "kecamatan_verified",
                    Some(format!("Audit Langsung Tim Kabupaten ({})", user.name)),
                    Some(today.clone()),
                    None,
                    None,
                    None,
                )
            }
        }
    };

    let insp_date = {
        let s = security::strict_sanitize_plain(&form.inspection_date, 20);
        if s.is_empty() {
            laravel::now().to_string().chars().take(10).collect()
        } else {
            s
        }
    };
    let sppg_name = security::strict_sanitize_plain(&form.sppg_name, 180);
    let sppg_code = security::strict_sanitize_plain(&form.sppg_id_code, 24);

    // Cek pembatasan Pengelola SPPG: tidak boleh mengirim self-asesmen baru jika masih ada yang terkirim/diproses/terbit tanpa status revisi
    if user.role == "pengelola_sppg" {
        let existing_mine = SppgAudit::query()
            .filter(SppgAudit::deleted_at.is_null())
            .get()
            .await?;
        let has_locked = existing_mine.iter().any(|a| {
            pengelola_can_access(&user, a)
                && matches!(
                    a.workflow_status.as_str(),
                    "self_assessment_submitted" | "kecamatan_verified" | "published"
                )
        });
        let has_revision = existing_mine.iter().any(|a| {
            pengelola_can_access(&user, a)
                && matches!(
                    a.workflow_status.as_str(),
                    "kecamatan_revision" | "kabupaten_revision"
                )
        });
        if has_locked && !has_revision {
            invalid!(sppg_name => "Self-Asesmen SPPG Anda sudah terkirim dan terkunci. Pengajuan ulang hanya dibuka apabila status dikembalikan untuk revisi.");
        }
    }

    // Hitung otomatis Versi Audit (v1, v2, v3, ...) untuk dapur SPPG dengan ID yang sama
    let same_code_records = SppgAudit::query()
        .filter(SppgAudit::deleted_at.is_null() & SppgAudit::sppg_id_code.eq(&sppg_code))
        .get()
        .await?;
    let next_version = same_code_records
        .iter()
        .map(|a| a.audit_version)
        .max()
        .unwrap_or(0)
        + 1;

    // Jika langsung diterbitkan (Audit Langsung Tim Kabupaten), arsipkan versi lama agar publik hanya tampil versi terbaru
    let mark_latest = if wf_status == "published" {
        for mut old in same_code_records {
            if old.is_latest {
                let _ = update!(old { is_latest: false }).await;
            }
        }
        true
    } else {
        same_code_records.iter().all(|a| a.workflow_status != "published")
    };

    let insp_no = format!(
        "SPPG-PSW/{}/{}-V{}",
        insp_date.replace('-', ""),
        &sppg_code,
        next_version
    );

    let created = create!(SppgAudit {
        inspection_number: Some(insp_no),
        inspection_date: insp_date,
        sppg_id_code: sppg_code,
        sppg_name: sppg_name.clone(),
        sppg_type: normalize_sppg_type(&form.sppg_type),
        district_name: district_name.clone(),
        village_name: non_empty(&security::strict_sanitize_plain(&form.village_name, 120)),
        address: non_empty(&security::strict_sanitize_multiline(&form.address, 400)),
        latitude: form.latitude.filter(|v| v.is_finite() && (-11.0..=6.0).contains(v)),
        longitude: form.longitude.filter(|v| v.is_finite() && (95.0..=141.0).contains(v)),
        owner_user_id: if user.role == "pengelola_sppg" { Some(user.id) } else { None },
        inspector_name: {
            let s = security::strict_sanitize_plain(&form.inspector_name, 140);
            if s.is_empty() { user.name.clone() } else { s }
        },
        beneficiary_count: pm,
        assessment_mode: mode,
        indicators_json: clean_ind_json,
        score_legalitas_sdm: scores.score_legalitas_sdm,
        score_keamanan_pangan: scores.score_keamanan_pangan,
        score_lahan_keselamatan: scores.score_lahan_keselamatan,
        total_score: scores.total_score,
        grade: scores.grade,
        recommendation: scores.recommendation,
        recommendation_reason: non_empty(&security::strict_sanitize_multiline(
            &form.recommendation_reason,
            1000,
        )),
        workflow_status: wf_status,
        kecamatan_verifier_name: kec_ver,
        kecamatan_verified_at: kec_at,
        kabupaten_verifier_name: kab_ver,
        kabupaten_verified_at: kab_at,
        satgas_leader_name: satgas_leader,
        audit_version: next_version,
        is_latest: mark_latest,
        created_by: Some(user.id),
        updated_by: Some(user.id),
    })
    .await?;

    let ip = Some(request.ip().to_string());
    let ua = request.header("user-agent").map(|s| s.chars().take(500).collect());
    ActivityLog::record(
        "sppg_audit.created",
        format!(
            "{} ({}) menyimpan {} untuk \"{sppg_name}\" (Kec. {district_name}, Skor: {}%).",
            user.name, user.role, mode, scores.total_score
        ),
        Some(user.id),
        ip,
        ua,
        Some(json!({ "id": created.id, "total_score": scores.total_score, "workflow_status": wf_status })),
    )
    .await;

    let msg = if user.role == "pengelola_sppg" {
        "Self-Asesmen SPPG berhasil dikirim dan menunggu verifikasi Operator Kecamatan."
    } else if wf_status == "published" {
        "Hasil Audit Langsung Lapangan Tim Kabupaten berhasil disimpan dan RESMI DITERBITKAN ke Peta Publik!"
    } else {
        "Data Audit Langsung SPPG berhasil disimpan dan diteruskan untuk validasi Kabupaten."
    };

    Ok(redirect!(admin_index).with("status", msg))
}

// ============================================================================
// 4. UPDATE SELF-ASSESSMENT / DIRECT AUDIT BY KECAMATAN OR SUPER ADMIN
// ============================================================================
pub async fn update_item(
    Authenticated(user): Authenticated<User>,
    mut sppg_audit: SppgAudit,
    req: ValidRequest<SppgAuditInput>,
) -> laravel::Result<Redirect> {
    if sppg_audit.deleted_at.is_some() {
        laravel::abort!(404);
    }

    // RBAC Ownership, District & Policy Check
    match user.role.as_str() {
        "super_admin" => {}
        "admin_kecamatan" => {
            let my_dist = user.district_name.as_deref().unwrap_or("").to_lowercase();
            if sppg_audit.district_name.to_lowercase() != my_dist {
                laravel::abort!(403);
            }
            if sppg_audit.assessment_mode == "self_assessment" {
                let settings = SiteSetting::current_or_seed().await?;
                if !settings.sppg_allow_kecamatan_edit {
                    laravel::abort!(403);
                }
            }
        }
        "pengelola_sppg" => {
            // Pengelola SPPG hanya dapat mengedit kembali apabila status dikembalikan untuk revisi
            let editable = matches!(
                sppg_audit.workflow_status.as_str(),
                "kecamatan_revision" | "kabupaten_revision"
            );
            if !pengelola_can_access(&user, &sppg_audit) || !editable {
                laravel::abort!(403);
            }
        }
        _ => laravel::abort!(403),
    }

    let (form, request) = req.into_parts();
    for val in [
        form.sppg_name.as_str(),
        form.sppg_id_code.as_str(),
        form.district_name.as_str(),
        form.village_name.as_str(),
        form.address.as_str(),
        form.inspector_name.as_str(),
        form.recommendation_reason.as_str(),
        form.indicators_json.as_str(),
    ] {
        if let Some(attack) = security::detect_malicious_payload(val) {
            security::record_blocked_attack(&request, "audit_sppg_update", attack, val).await;
            invalid!(sppg_name => "Perubahan ditolak karena mengandung pola skrip atau karakter berbahaya.");
        }
    }

    let mut indicators: SppgIndicators =
        serde_json::from_str(&form.indicators_json).unwrap_or_default();
    if let Err(reason) = sanitize_and_guard_indicators(&mut indicators, &request).await {
        invalid!(sppg_name => reason);
    }
    let pm = form.beneficiary_count.clamp(1, 50000);
    let scores = calculate_bgn_scores(&indicators, pm);
    let clean_ind_json = serde_json::to_string(&indicators).unwrap_or_else(|_| "{}".to_owned());
    let next_status = if user.role == "pengelola_sppg" {
        "self_assessment_submitted".to_owned()
    } else {
        sppg_audit.workflow_status.clone()
    };

    let sppg_name = security::strict_sanitize_plain(&form.sppg_name, 180);
    let id = sppg_audit.id;

    update!(sppg_audit {
        sppg_name: sppg_name.clone(),
        sppg_id_code: security::strict_sanitize_plain(&form.sppg_id_code, 24),
        sppg_type: normalize_sppg_type(&form.sppg_type),
        village_name: non_empty(&security::strict_sanitize_plain(&form.village_name, 120)),
        address: non_empty(&security::strict_sanitize_multiline(&form.address, 400)),
        latitude: form.latitude.filter(|v| v.is_finite() && (-11.0..=6.0).contains(v)),
        longitude: form.longitude.filter(|v| v.is_finite() && (95.0..=141.0).contains(v)),
        beneficiary_count: pm,
        indicators_json: clean_ind_json,
        score_legalitas_sdm: scores.score_legalitas_sdm,
        score_keamanan_pangan: scores.score_keamanan_pangan,
        score_lahan_keselamatan: scores.score_lahan_keselamatan,
        total_score: scores.total_score,
        grade: scores.grade,
        recommendation: scores.recommendation,
        recommendation_reason: non_empty(&security::strict_sanitize_multiline(
            &form.recommendation_reason,
            1000,
        )),
        workflow_status: next_status,
        updated_by: Some(user.id),
    })
    .await?;

    let ip = Some(request.ip().to_string());
    let ua = request.header("user-agent").map(|s| s.chars().take(500).collect());
    ActivityLog::record(
        "sppg_audit.updated",
        format!(
            "{} memperbarui penilaian SPPG \"{sppg_name}\" (Skor terbaru: {}%).",
            user.name, scores.total_score
        ),
        Some(user.id),
        ip,
        ua,
        Some(json!({ "id": id, "total_score": scores.total_score })),
    )
    .await;

    Ok(redirect!(admin_index).with("status", "Data penilaian SPPG berhasil diperbarui."))
}

// ============================================================================
// 5. TAHAP 2: VERIFIKASI OPERATOR KECAMATAN
// ============================================================================
pub async fn verify_kecamatan(
    Authenticated(user): Authenticated<User>,
    mut sppg_audit: SppgAudit,
    req: ValidRequest<SppgVerifyInput>,
) -> laravel::Result<Redirect> {
    if !matches!(user.role.as_str(), "admin_kecamatan" | "super_admin") {
        laravel::abort!(403);
    }
    if user.role == "admin_kecamatan" {
        let my_dist = user.district_name.as_deref().unwrap_or("").to_lowercase();
        if sppg_audit.district_name.to_lowercase() != my_dist {
            laravel::abort!(403);
        }
    }

    let (form, request) = req.into_parts();
    if let Some(attack) = security::detect_malicious_payload(&form.notes) {
        security::record_blocked_attack(&request, "sppg_verify_kecamatan", attack, &form.notes)
            .await;
        invalid!(notes => "Catatan ditolak karena mengandung pola skrip berbahaya.");
    }

    let next_status = if form.decision.eq_ignore_ascii_case("approve") {
        "kecamatan_verified"
    } else {
        "kecamatan_revision"
    };
    let notes = non_empty(&security::strict_sanitize_multiline(&form.notes, 1000));
    let today: String = laravel::now().to_string().chars().take(10).collect();
    let sppg_name = sppg_audit.sppg_name.clone();
    let id = sppg_audit.id;

    update!(sppg_audit {
        workflow_status: next_status,
        kecamatan_verifier_name: Some(user.name.clone()),
        kecamatan_verified_at: Some(today),
        kecamatan_notes: notes,
        updated_by: Some(user.id),
    })
    .await?;

    let ip = Some(request.ip().to_string());
    let ua = request.header("user-agent").map(|s| s.chars().take(500).collect());
    ActivityLog::record(
        "sppg_audit.kecamatan_verified",
        format!(
            "Verifikasi Kecamatan ({next_status}) untuk SPPG \"{sppg_name}\" oleh {}.",
            user.name
        ),
        Some(user.id),
        ip,
        ua,
        Some(json!({ "id": id, "status": next_status })),
    )
    .await;

    let msg = if next_status == "kecamatan_verified" {
        "SPPG disetujui tingkat Kecamatan dan diteruskan ke validasi Kabupaten (BAPPERIDA)."
    } else {
        "SPPG dikembalikan ke Pengelola SPPG untuk perbaikan sesuai catatan Kecamatan."
    };

    Ok(redirect!(admin_index).with("status", msg))
}

// ============================================================================
// 6. TAHAP 3: VALIDASI FINAL & PENERBITAN KABUPATEN (SUPER ADMIN)
// ============================================================================
pub async fn verify_kabupaten(
    Authenticated(user): Authenticated<User>,
    mut sppg_audit: SppgAudit,
    req: ValidRequest<SppgVerifyInput>,
) -> laravel::Result<Redirect> {
    if user.role != "super_admin" {
        laravel::abort!(403);
    }

    let (form, request) = req.into_parts();
    if let Some(attack) = security::detect_malicious_payload(&form.notes) {
        security::record_blocked_attack(&request, "sppg_verify_kabupaten", attack, &form.notes)
            .await;
        invalid!(notes => "Catatan ditolak karena mengandung pola skrip berbahaya.");
    }

    let next_status = if form.decision.eq_ignore_ascii_case("approve") {
        "published"
    } else {
        "kabupaten_revision"
    };
    let notes = non_empty(&security::strict_sanitize_multiline(&form.notes, 1000));
    let leader = {
        let s = security::strict_sanitize_plain(&form.satgas_leader_name, 140);
        if s.is_empty() {
            "Ketua Satgas Percepatan MBG Kab. Pringsewu".to_owned()
        } else {
            s
        }
    };
    let today: String = laravel::now().to_string().chars().take(10).collect();
    let sppg_name = sppg_audit.sppg_name.clone();
    let sppg_code = sppg_audit.sppg_id_code.clone();
    let id = sppg_audit.id;

    // Jika disahkan & terbit publik, tandai versi lama dapur ini menjadi is_latest = false
    if next_status == "published" {
        let siblings = SppgAudit::query()
            .filter(SppgAudit::deleted_at.is_null() & SppgAudit::sppg_id_code.eq(&sppg_code))
            .get()
            .await?;
        for mut old in siblings {
            if old.id != id && old.is_latest {
                let _ = update!(old { is_latest: false }).await;
            }
        }
    }

    update!(sppg_audit {
        workflow_status: next_status,
        kabupaten_verifier_name: Some(user.name.clone()),
        kabupaten_verified_at: Some(today),
        kabupaten_notes: notes.clone(),
        recommendation_reason: notes.or(sppg_audit.recommendation_reason.clone()),
        satgas_leader_name: Some(leader),
        is_latest: if next_status == "published" { true } else { sppg_audit.is_latest },
        updated_by: Some(user.id),
    })
    .await?;

    let ip = Some(request.ip().to_string());
    let ua = request.header("user-agent").map(|s| s.chars().take(500).collect());
    ActivityLog::record(
        "sppg_audit.kabupaten_verified",
        format!(
            "Validasi Kabupaten ({next_status}) untuk SPPG \"{sppg_name}\" oleh {}.",
            user.name
        ),
        Some(user.id),
        ip,
        ua,
        Some(json!({ "id": id, "status": next_status })),
    )
    .await;

    let msg = if next_status == "published" {
        "Hasil akhir Audit SPPG disetujui Kabupaten dan RESMI DITERBITKAN ke Peta Spasial Publik!"
    } else {
        "SPPG dikembalikan untuk revisi sesuai catatan Kabupaten."
    };

    Ok(redirect!(admin_index).with("status", msg))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut sppg_audit: SppgAudit,
    request: Request,
) -> laravel::Result<Redirect> {
    if user.role != "super_admin" {
        laravel::abort!(403);
    }
    let id = sppg_audit.id;
    let name = sppg_audit.sppg_name.clone();
    update!(sppg_audit {
        deleted_at: Some(laravel::now()),
        updated_by: Some(user.id),
    })
    .await?;

    let ip = Some(request.ip().to_string());
    let ua = request.header("user-agent").map(|s| s.chars().take(500).collect());
    ActivityLog::record(
        "sppg_audit.deleted",
        format!("Menghapus (soft-delete) data Audit SPPG \"{name}\"."),
        Some(user.id),
        ip,
        ua,
        Some(json!({ "id": id })),
    )
    .await;

    Ok(redirect!(admin_index).with("status", "Data Audit SPPG berhasil dihapus."))
}

pub async fn upload_evidence(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<UploadSppgEvidenceInput>,
) -> laravel::Result<Json<serde_json::Value>> {
    if !matches!(
        user.role.as_str(),
        "super_admin" | "admin_kecamatan" | "pengelola_sppg"
    ) {
        laravel::abort!(403);
    }

    let (form, _request) = req.into_parts();
    let file = form.photo_file;
    if file.size() == 0 || file.size() > 4 * 1024 * 1024 {
        invalid!(photo_file => "Ukuran foto dokumentasi maksimal 4 MB.");
    }
    let bytes = file.bytes().await?;
    let Some(ext) = detect_safe_image_ext(&bytes) else {
        invalid!(photo_file => "Format foto tidak valid. Gunakan file JPG, PNG, atau WebP asli.");
    };

    let hex: String = {
        let mut rng = rand::rng();
        let rand_bytes: [u8; 12] = rng.random();
        rand_bytes.iter().map(|b| format!("{b:02x}")).collect()
    };
    let filename = format!("sppg_ev_{hex}.{ext}");
    let dir = PathBuf::from("public").join("uploads").join("sppg_evidence");
    tokio::fs::create_dir_all(&dir).await?;
    tokio::fs::write(dir.join(&filename), &bytes).await?;

    Ok(Json(json!({
        "url": format!("/uploads/sppg_evidence/{filename}"),
    })))
}

fn detect_safe_image_ext(bytes: &[u8]) -> Option<&'static str> {
    if bytes.len() >= 8 && bytes[..8] == [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A] {
        return Some("png");
    }
    if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
        return Some("jpg");
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some("webp");
    }
    None
}

// ============================================================================
// 7. DOKUMEN FORMULIR HASIL AUDIT PDF RESMI STANDAR BGN (/audit-sppg/{id}/pdf)
//    Bisa diunduh / dicetak PDF oleh Publik (jika published) & Semua Role Login
// ============================================================================
pub async fn pdf_report(
    sppg_audit: SppgAudit,
    request: Request,
) -> laravel::Result<Response> {
    if sppg_audit.deleted_at.is_some() {
        laravel::abort!(404);
    }

    // Jika belum published, hanya boleh diakses oleh pengguna yang sudah login dengan izin sesuai
    if sppg_audit.workflow_status != "published" {
        let user_opt = request.user::<User>().await.ok().flatten();
        match user_opt {
            Some(u) if u.role == "super_admin" => {}
            Some(u) if u.role == "admin_kecamatan" => {
                let d = u.district_name.as_deref().unwrap_or("").to_lowercase();
                if sppg_audit.district_name.to_lowercase() != d {
                    laravel::abort!(403);
                }
            }
            Some(u) if u.role == "pengelola_sppg" => {
                if !pengelola_can_access(&u, &sppg_audit) {
                    laravel::abort!(403);
                }
            }
            _ => laravel::abort!(403),
        }
    }

    let ind: SppgIndicators =
        serde_json::from_str(&sppg_audit.indicators_json).unwrap_or_default();
    let sc = calculate_bgn_scores(&ind, sppg_audit.beneficiary_count);
    let html = render_official_bgn_pdf_html(&sppg_audit, &sc);

    let mut res = Response::new(html);
    res.headers_mut().insert(
        header::CONTENT_TYPE,
        "text/html; charset=utf-8".parse().unwrap(),
    );
    Ok(res)
}

fn serialize_audit_item(a: &SppgAudit) -> serde_json::Value {
    let ind: SppgIndicators = serde_json::from_str(&a.indicators_json).unwrap_or_default();
    let breakdown = calculate_bgn_scores(&ind, a.beneficiary_count);
    json!({
        "id": a.id,
        "inspection_number": a.inspection_number,
        "inspection_date": a.inspection_date,
        "sppg_id_code": a.sppg_id_code,
        "sppg_name": a.sppg_name,
        "sppg_type": a.sppg_type,
        "district_name": a.district_name,
        "village_name": a.village_name,
        "address": a.address,
        "latitude": a.latitude,
        "longitude": a.longitude,
        "inspector_name": a.inspector_name,
        "beneficiary_count": a.beneficiary_count,
        "assessment_mode": a.assessment_mode,
        "indicators": ind,
        "breakdown": breakdown,
        "score_legalitas_sdm": a.score_legalitas_sdm,
        "score_keamanan_pangan": a.score_keamanan_pangan,
        "score_lahan_keselamatan": a.score_lahan_keselamatan,
        "total_score": a.total_score,
        "grade": a.grade,
        "recommendation": a.recommendation,
        "recommendation_reason": a.recommendation_reason,
        "workflow_status": a.workflow_status,
        "kecamatan_verifier_name": a.kecamatan_verifier_name,
        "kecamatan_verified_at": a.kecamatan_verified_at,
        "kecamatan_notes": a.kecamatan_notes,
        "kabupaten_verifier_name": a.kabupaten_verifier_name,
        "kabupaten_verified_at": a.kabupaten_verified_at,
        "kabupaten_notes": a.kabupaten_notes,
        "satgas_leader_name": a.satgas_leader_name,
        "audit_version": a.audit_version,
        "is_latest": a.is_latest,
    })
}

fn pengelola_can_access(user: &User, a: &SppgAudit) -> bool {
    if a.owner_user_id == Some(user.id) || a.created_by == Some(user.id) {
        return true;
    }
    let my_dist = user
        .district_name
        .as_deref()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    !my_dist.is_empty()
        && a.district_name.trim().to_ascii_lowercase() == my_dist
        && a.owner_user_id.is_none()
        && a.workflow_status != "published"
}

async fn sanitize_and_guard_indicators(
    ind: &mut SppgIndicators,
    request: &Request,
) -> Result<(), &'static str> {
    let text_fields = [
        ind.slhs_expiry_date.as_str(),
        ind.halal_expiry_date.as_str(),
        ind.head_name.as_str(),
        ind.head_phone.as_str(),
        ind.nutritionist_name.as_str(),
        ind.finance_name.as_str(),
        ind.chef_name.as_str(),
        ind.chef_paklaring_number.as_str(),
        ind.apar_expiry_date.as_str(),
        ind.production_flow_video_url.as_str(),
    ];

    for val in text_fields {
        if !val.is_empty()
            && let Some(attack) = security::detect_malicious_payload(val)
        {
            security::record_blocked_attack(request, "audit_sppg_indicators", attack, val).await;
            return Err(
                "Data indikator ditolak oleh Active WAF karena mengandung pola skrip atau injeksi berbahaya.",
            );
        }
    }

    // Validasi ketat URL video: hanya izinkan skema http:// atau https://
    let trimmed_url = ind.production_flow_video_url.trim().to_owned();
    if !trimmed_url.is_empty() {
        let lower = trimmed_url.to_ascii_lowercase();
        if !(lower.starts_with("https://") || lower.starts_with("http://")) {
            security::record_blocked_attack(
                request,
                "audit_sppg_video_url",
                "unsafe_url_scheme",
                &trimmed_url,
            )
            .await;
            return Err("Tautan video alur produksi wajib diawali https:// atau http://.");
        }
        ind.production_flow_video_url = security::strict_sanitize_plain(&trimmed_url, 300);
    } else {
        ind.production_flow_video_url.clear();
    }

    // Sanitasi seluruh string indikator
    ind.slhs_expiry_date = security::strict_sanitize_plain(&ind.slhs_expiry_date, 20);
    ind.halal_expiry_date = security::strict_sanitize_plain(&ind.halal_expiry_date, 20);
    ind.apar_expiry_date = security::strict_sanitize_plain(&ind.apar_expiry_date, 20);
    ind.head_name = security::strict_sanitize_plain(&ind.head_name, 120);
    ind.head_phone = ind
        .head_phone
        .chars()
        .filter(|c| c.is_ascii_digit() || matches!(c, '+' | '-' | ' '))
        .take(24)
        .collect();
    ind.nutritionist_name = security::strict_sanitize_plain(&ind.nutritionist_name, 120);
    ind.finance_name = security::strict_sanitize_plain(&ind.finance_name, 120);
    ind.chef_name = security::strict_sanitize_plain(&ind.chef_name, 120);
    ind.chef_paklaring_number = security::strict_sanitize_plain(&ind.chef_paklaring_number, 100);

    // Batasi rentang angka agar tidak bisa dimanipulasi payload JSON ekstrem
    ind.chiller_unit_count = ind.chiller_unit_count.clamp(0, 100);
    ind.freezer_unit_count = ind.freezer_unit_count.clamp(0, 100);
    ind.stove_high_pressure_count = ind.stove_high_pressure_count.clamp(0, 100);
    ind.stove_low_pressure_count = ind.stove_low_pressure_count.clamp(0, 100);
    ind.cctv_unit_count = ind.cctv_unit_count.clamp(0, 200);
    ind.chiller_temp_celsius = ind.chiller_temp_celsius.map(|t| t.clamp(-50.0, 60.0));
    ind.freezer_temp_celsius = ind.freezer_temp_celsius.map(|t| t.clamp(-80.0, 60.0));
    ind.land_area_sqm = ind.land_area_sqm.clamp(0.0, 100_000.0);
    ind.building_area_sqm = ind.building_area_sqm.clamp(0.0, 100_000.0);
    ind.internet_download_mbps = ind.internet_download_mbps.clamp(0.0, 10_000.0);

    // Sanitasi ketat path foto dokumentasi 14 indikator (hanya izinkan /uploads/sppg_evidence/...)
    let mut clean_photos = std::collections::BTreeMap::new();
    for idx in 1..=14 {
        let key = format!("{idx:02}");
        if let Some(raw_path) = ind.evidence_photos.get(&key) {
            let trimmed = raw_path.trim();
            if trimmed.starts_with("/uploads/sppg_evidence/")
                && !trimmed.contains("..")
                && trimmed.len() <= 200
            {
                clean_photos.insert(key, trimmed.to_owned());
            }
        }
    }
    ind.evidence_photos = clean_photos;

    Ok(())
}

fn normalize_sppg_type(raw: &str) -> &'static str {
    match raw.trim() {
        "Mandiri" => "Mandiri",
        "Khusus" => "Khusus",
        "Terpencil" => "Terpencil",
        "Sekolah Rakyat" => "Sekolah Rakyat",
        _ => "BGN",
    }
}

fn non_empty(s: &str) -> Option<String> {
    let t = s.trim();
    if t.is_empty() { None } else { Some(t.to_owned()) }
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn render_official_bgn_pdf_html(
    a: &SppgAudit,
    sc: &crate::models::SppgScoreBreakdown,
) -> String {
    let rec_label = match a.recommendation.as_str() {
        "layak_dilanjutkan" => "LAYAK DILANJUTKAN (MEMENUHI STANDAR BGN)",
        "layak_dengan_perbaikan" => "LAYAK DENGAN CATATAN PERBAIKAN",
        _ => "TIDAK LAYAK / PERLU PERBAIKAN MENYELURUH",
    };
    let status_label = match a.workflow_status.as_str() {
        "published" => "DISAHKAN & DITERBITKAN (VALIDASI 3 TINGKAT SELESAI)",
        "kecamatan_verified" => "TERVERIFIKASI KECAMATAN (MENUNGGU PENGESAHAN KABUPATEN)",
        "kecamatan_revision" => "PERLU REVISI (CATATAN KECAMATAN)",
        "kabupaten_revision" => "PERLU REVISI (CATATAN KABUPATEN)",
        _ => "SELF-ASESMEN TERKIRIM (MENUNGGU VERIFIKASI KECAMATAN)",
    };

    let rows = [
        ("01", "Legalitas Dokumen (SLHS & Sertifikat Halal)", "12%", sc.ind_01_legalitas),
        ("02", "Staff di SPPG (Kepala, Pengawas Gizi, Keuangan)", "5%", sc.ind_02_staff),
        ("03", "Chef (Kehadiran & Pengalaman / Paklaring >= 1 Thn)", "6%", sc.ind_03_chef),
        ("04", "Sumber Air Minum (RO / Galon / PDAM)", "7%", sc.ind_04_air_minum),
        ("05", "Sumber Air Masak (RO / Galon / PDAM)", "9%", sc.ind_05_air_masak),
        ("06", "Rantai Dingin (Chiller <= 5°C & Freezer <= -18°C)", "11%", sc.ind_06_rantai_dingin),
        ("07", "Kompor High/Low Pressure & Rasio PM", "4%", sc.ind_07_kompor),
        ("08", "Sanitasi Dasar (5 Titik Wastafel, IPAL, Grease Trap)", "12%", sc.ind_08_sanitasi),
        ("09", "APAR (Ketersediaan & Masa Berlaku)", "5%", sc.ind_09_apar),
        ("10", "Label Ompreng (Batas Waktu & Larangan Bawa Pulang)", "3%", sc.ind_10_label),
        ("11", "Luasan Lahan & Bangunan SPPG", "7%", sc.ind_11_luasan),
        ("12", "Gudang Kering & Basah (Rak & Palet)", "8%", sc.ind_12_gudang),
        ("13", "Alur Produksi & Video Dokumentasi", "8%", sc.ind_13_alur),
        ("14", "CCTV 10 Titik Kritis & Kecepatan Internet", "3%", sc.ind_14_cctv_net),
    ];

    let mut table_rows = String::new();
    for (no, name, bobot, score) in rows {
        table_rows.push_str(&format!(
            "<tr><td style=\"text-align:center;font-weight:700\">{no}</td><td>{name}</td><td style=\"text-align:center\">{bobot}</td><td style=\"text-align:center;font-weight:700;color:#024425\">{score:.2}%</td></tr>"
        ));
    }

    format!(
        r##"<!DOCTYPE html>
<html lang="id">
<head>
<meta charset="utf-8">
<title>Formulir Hasil Audit SPPG MBG - {sppg_name}</title>
<style>
  @page {{ size: A4 portrait; margin: 8mm 10mm; }}
  * {{ box-sizing: border-box; -webkit-print-color-adjust: exact !important; print-color-adjust: exact !important; }}
  body {{ font-family: 'Plus Jakarta Sans', 'Segoe UI', Arial, sans-serif; color: #0f172a; margin: 0; padding: 16px; background: #e2e8f0; }}
  .no-print {{ max-width: 210mm; margin: 0 auto 12px; display: flex; justify-content: space-between; align-items: center; gap: 10px; }}
  .btn {{ background: #024425; color: #fff; border: none; padding: 9px 16px; border-radius: 7px; font-weight: 700; font-size: 12.5px; cursor: pointer; text-decoration: none; }}
  .btn:hover {{ background: #006c3a; }}
  .btn-light {{ background: #fff; color: #024425; border: 1px solid #cbd5e1; }}
  .sheet {{ width: 210mm; min-height: 280mm; margin: 0 auto; background: #fff; padding: 9mm 11mm; border: 1px solid #cbd5e1; border-radius: 6px; box-shadow: 0 8px 24px rgba(15, 23, 42, 0.08); }}
  .kop {{ display: flex; align-items: center; gap: 12px; border-bottom: 2.5px double #024425; padding-bottom: 7px; margin-bottom: 8px; }}
  .kop img {{ width: 44px; height: auto; flex-shrink: 0; }}
  .kop h1 {{ margin: 0; font-size: 11px; letter-spacing: .04em; color: #024425; font-weight: 800; }}
  .kop h2 {{ margin: 1px 0; font-size: 13.5px; color: #0f172a; font-weight: 900; }}
  .kop p {{ margin: 0; font-size: 9.5px; color: #475569; }}
  .status-bar {{ display: flex; justify-content: space-between; align-items: center; margin-bottom: 6px; gap: 8px; }}
  .badge {{ display: inline-block; padding: 3px 8px; border-radius: 4px; font-size: 9.5px; font-weight: 800; background: #ecfdf5; color: #024425; border: 1px solid #a7f3d0; }}
  .meta {{ width: 100%; border-collapse: collapse; margin: 0 0 8px; font-size: 9.8px; line-height: 1.28; }}
  .meta td {{ padding: 3.5px 6px; border: 1px solid #cbd5e1; vertical-align: top; }}
  .meta td.lbl {{ background: #f8fafc; font-weight: 700; width: 20%; color: #334155; white-space: nowrap; }}
  .scores {{ width: 100%; border-collapse: collapse; font-size: 9.6px; line-height: 1.22; }}
  .scores th {{ background: #024425; color: #fff; padding: 4.5px 6px; border: 1px solid #024425; font-weight: 700; }}
  .scores td {{ padding: 3.5px 6px; border: 1px solid #cbd5e1; }}
  .scores tbody tr:nth-child(even) {{ background: #f8fafc; }}
  .summary-box {{ margin-top: 8px; padding: 8px 12px; background: #f0fdf4; border: 1.5px solid #006c3a; border-radius: 5px; display: flex; justify-content: space-between; align-items: center; gap: 12px; }}
  .notes-box {{ margin-top: 8px; font-size: 9.4px; line-height: 1.38; background: #f8fafc; padding: 7px 10px; border-radius: 5px; border: 1px solid #cbd5e1; }}
  .sign-grid {{ display: grid; grid-template-columns: repeat(3, 1fr); gap: 10px; margin-top: 10px; text-align: center; font-size: 9.4px; }}
  .sign-box {{ border: 1px solid #cbd5e1; border-radius: 5px; padding: 7px 8px; min-height: 76px; display: flex; flex-direction: column; justify-content: space-between; }}
  .sign-line {{ font-weight: 700; border-top: 1px dashed #94a3b8; padding-top: 4px; margin-top: 26px; font-size: 9.5px; color: #0f172a; }}
  .doc-foot {{ margin-top: 8px; padding-top: 5px; border-top: 1px solid #e2e8f0; display: flex; justify-content: space-between; font-size: 8px; color: #64748b; }}
  @media print {{
    html, body {{ width: 210mm; height: 297mm; margin: 0; padding: 0; background: #fff; overflow: hidden; }}
    .no-print {{ display: none !important; }}
    .sheet {{ width: 100%; min-height: auto; margin: 0; padding: 0; border: none; border-radius: 0; box-shadow: none; break-inside: avoid; page-break-after: avoid; }}
  }}
</style>
</head>
<body>
  <div class="no-print">
    <a href="javascript:history.back()" class="btn btn-light">&larr; Kembali</a>
    <div style="font-size:12px;color:#334155;font-weight:600;">Format Cetak Otomatis: 1 Lembar Kertas A4 (Portrait)</div>
    <button onclick="printFitA4()" class="btn">Cetak / Simpan sebagai PDF (1 Halaman A4)</button>
  </div>
  <div class="sheet" id="a4-sheet">
    <div class="kop">
      <img src="/images/logo_pringsewu.png" alt="Logo Kabupaten Pringsewu">
      <div>
        <h1>PEMERINTAH KABUPATEN PRINGSEWU &bull; SATGAS PERCEPATAN MBG</h1>
        <h2>FORMULIR HASIL AUDIT KELAYAKAN OPERASIONAL SPPG</h2>
        <p>Badan Perencanaan Pembangunan, Riset dan Inovasi Daerah (BAPPERIDA) &mdash; Standar Penilaian 14 Indikator Badan Gizi Nasional (BGN) RI</p>
      </div>
    </div>

    <div class="status-bar">
      <span class="badge">{status_label}</span>
      <span style="font-size:9.5px;font-family:monospace;color:#475569;font-weight:700;">No: {insp_no}</span>
    </div>

    <table class="meta">
      <tr><td class="lbl">Nama Dapur SPPG</td><td><strong>{sppg_name}</strong></td><td class="lbl">ID SPPG (8 Digit)</td><td><code>{sppg_code}</code> ({sppg_type})</td></tr>
      <tr><td class="lbl">Wilayah Kecamatan</td><td>Kec. {district} {village}</td><td class="lbl">Tanggal Penilaian</td><td>{insp_date}</td></tr>
      <tr><td class="lbl">Alamat &amp; Koordinat</td><td>{address} ({coords})</td><td class="lbl">Kapasitas Penerima</td><td><strong>{pm} Porsi / Hari</strong></td></tr>
      <tr><td class="lbl">Penilai / Pengisi</td><td>{inspector}</td><td class="lbl">UUID Audit ISO</td><td><code style="font-size:8.5px">{uuid}</code></td></tr>
    </table>

    <table class="scores">
      <thead>
        <tr><th style="width:34px">No</th><th style="text-align:left">14 Indikator Resmi Kelayakan Operasional SPPG (BGN)</th><th style="width:54px">Bobot</th><th style="width:74px">Skor</th></tr>
      </thead>
      <tbody>
        {table_rows}
      </tbody>
    </table>

    <div class="summary-box">
      <div>
        <div style="font-size:9.5px;font-weight:800;color:#006c3a;text-transform:uppercase;letter-spacing:.03em">Kesimpulan &amp; Rekomendasi Akhir</div>
        <div style="font-size:12.5px;font-weight:900;color:#024425;margin-top:1px">{rec_label}</div>
        <div style="font-size:9.5px;color:#334155;margin-top:3px">
          Legalitas &amp; SDM: <strong>{p1:.2}%</strong>/23% &bull; Keamanan Pangan: <strong>{p2:.2}%</strong>/65% &bull; Lahan &amp; Keselamatan: <strong>{p3:.2}%</strong>/12%
        </div>
      </div>
      <div style="text-align:right;flex-shrink:0">
        <div style="font-size:22px;font-weight:900;color:#024425;line-height:1">{total:.2}%</div>
        <div style="font-size:10.5px;font-weight:800;color:#006c3a;margin-top:2px">{grade}</div>
      </div>
    </div>

    <div class="notes-box">
      <div><strong>Catatan Verifikasi Kecamatan:</strong> {kec_notes}</div>
      <div style="margin-top:2px"><strong>Catatan Pengesahan Kabupaten:</strong> {kab_notes}</div>
    </div>

    <div class="sign-grid">
      <div class="sign-box">
        <div><strong>Tahap 1: Pengelola SPPG</strong><br><span style="color:#64748b;font-size:8.5px">Self-Asesmen</span></div>
        <div class="sign-line">{inspector}</div>
      </div>
      <div class="sign-box">
        <div><strong>Tahap 2: Verifikator Kecamatan</strong><br><span style="color:#64748b;font-size:8.5px">{kec_date}</span></div>
        <div class="sign-line">{kec_ver}</div>
      </div>
      <div class="sign-box">
        <div><strong>Tahap 3: Satgas Kabupaten</strong><br><span style="color:#64748b;font-size:8.5px">{kab_date}</span></div>
        <div class="sign-line">{kab_ver}</div>
      </div>
    </div>

    <div class="doc-foot">
      <span>Dokumen resmi diterbitkan secara elektronik melalui Portal BAPPERIDA Kab. Pringsewu (bapperida.pringsewukab.go.id)</span>
      <span>UUID: {uuid}</span>
    </div>
  </div>
  <script>
    function fitSinglePageA4() {{
      var el = document.getElementById('a4-sheet');
      if (!el) return;
      el.style.zoom = '1';
      var maxPrintHeightPx = 1045;
      var h = el.scrollHeight;
      if (h > maxPrintHeightPx) {{
        el.style.zoom = (maxPrintHeightPx / h).toFixed(3);
      }}
    }}
    function printFitA4() {{
      fitSinglePageA4();
      window.print();
    }}
    window.addEventListener('beforeprint', fitSinglePageA4);
    window.addEventListener('afterprint', function () {{
      var el = document.getElementById('a4-sheet');
      if (el) el.style.zoom = '1';
    }});
  </script>
</body>
</html>"##,
        sppg_name = esc(&a.sppg_name),
        status_label = status_label,
        insp_no = esc(a.inspection_number.as_deref().unwrap_or("-")),
        sppg_code = esc(&a.sppg_id_code),
        sppg_type = esc(&a.sppg_type),
        district = esc(&a.district_name),
        village = a.village_name.as_deref().map(|v| format!("• Pekon {}", esc(v))).unwrap_or_default(),
        insp_date = esc(&a.inspection_date),
        address = esc(a.address.as_deref().unwrap_or("-")),
        coords = match (a.latitude, a.longitude) {
            (Some(la), Some(lo)) => format!("{la:.5}, {lo:.5}"),
            _ => "-".to_owned(),
        },
        pm = a.beneficiary_count,
        inspector = esc(&a.inspector_name),
        uuid = a.id,
        table_rows = table_rows,
        rec_label = rec_label,
        p1 = a.score_legalitas_sdm,
        p2 = a.score_keamanan_pangan,
        p3 = a.score_lahan_keselamatan,
        total = a.total_score,
        grade = esc(&a.grade),
        kec_notes = esc(a.kecamatan_notes.as_deref().unwrap_or("-")),
        kab_notes = esc(a.kabupaten_notes.as_deref().or(a.recommendation_reason.as_deref()).unwrap_or("-")),
        kec_date = esc(a.kecamatan_verified_at.as_deref().unwrap_or("Menunggu")),
        kec_ver = esc(a.kecamatan_verifier_name.as_deref().unwrap_or("Belum Diverifikasi")),
        kab_date = esc(a.kabupaten_verified_at.as_deref().unwrap_or("Menunggu")),
        kab_ver = esc(a.satgas_leader_name.as_deref().or(a.kabupaten_verifier_name.as_deref()).unwrap_or("Menunggu Pengesahan")),
    )
}
