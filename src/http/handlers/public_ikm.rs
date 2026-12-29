use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::models::{ActivityLog, IkmResponse, SiteSetting};
use crate::services::security;

#[laravel::input]
#[validate(anyone)]
pub struct PublicIkmSurveyInput {
    #[serde(default)]
    pub respondent_name: String,
    #[validate(required, min_length(1), max_length(10))]
    pub gender: String,
    #[validate(required, min_length(2), max_length(20))]
    pub age_group: String,
    #[validate(required, min_length(2), max_length(30))]
    pub education: String,
    #[validate(required, min_length(2), max_length(60))]
    pub occupation: String,
    #[validate(required, min_length(3), max_length(120))]
    pub service_type: String,
    pub u1_persyaratan: i32,
    pub u2_prosedur: i32,
    pub u3_waktu: i32,
    pub u4_biaya: i32,
    pub u5_produk: i32,
    pub u6_kompetensi: i32,
    pub u7_perilaku: i32,
    pub u8_pengaduan: i32,
    pub u9_sarana: i32,
    #[serde(default)]
    pub feedback: Option<String>,
    /// Honeypot anti-bot
    #[serde(default)]
    pub website_hp: String,
}

pub async fn layanan() -> laravel::Result<Page> {
    IkmResponse::seed_defaults_if_empty().await?;
    let settings = SiteSetting::current_or_seed().await?;
    let page_config = crate::http::handlers::admin_layanan::load_service_page_config(&settings);

    let rows = IkmResponse::query()
        .filter(IkmResponse::deleted_at.is_null() & IkmResponse::is_verified.eq(true))
        .get()
        .await?;

    let ikm_summary = compute_summary(&rows);

    Ok(inertia::render(
        "Public/Layanan",
        props! {
            ikm_summary,
            page_config,
        },
    ))
}

pub async fn pengajuan_data() -> laravel::Result<Page> {
    let settings = SiteSetting::current_or_seed().await?;

    let image_path = if settings.data_request_popup_image_path.trim().is_empty() {
        "/images/layanan/alur-ppid-pringsewu.jpg".to_owned()
    } else {
        settings.data_request_popup_image_path.clone()
    };

    let popup = json!({
        "enabled": settings.data_request_popup_enabled,
        "title": settings.data_request_popup_title,
        "subtitle": settings.data_request_popup_subtitle,
        "image_path": image_path,
        "link_url": settings.data_request_popup_link_url,
    });

    Ok(inertia::render(
        "Public/PengajuanData",
        props! {
            popup,
        },
    ))
}

pub async fn index() -> laravel::Result<Page> {
    IkmResponse::seed_defaults_if_empty().await?;

    let rows = IkmResponse::query()
        .filter(IkmResponse::deleted_at.is_null() & IkmResponse::is_verified.eq(true))
        .order_by(IkmResponse::created_at.desc())
        .get()
        .await?;

    let summary = compute_summary(&rows);
    let recent_feedback: Vec<serde_json::Value> = rows
        .iter()
        .filter(|r| r.feedback.as_deref().map(|s| !s.trim().is_empty()).unwrap_or(false))
        .take(12)
        .map(|r| {
            json!({
                "id": r.id,
                "respondent_name": r.respondent_name,
                "occupation": r.occupation,
                "service_type": r.service_type,
                "ikm_score": r.ikm_score,
                "feedback": r.feedback,
                "survey_year": r.survey_year,
                "created_at": r.created_at,
            })
        })
        .collect();

    Ok(inertia::render(
        "Public/Ikm",
        props! {
            summary,
            recentFeedback => recent_feedback,
        },
    ))
}

pub async fn store(req: ValidRequest<PublicIkmSurveyInput>) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();

    // Honeypot anti-bot
    if !form.website_hp.trim().is_empty() {
        return Ok(redirect!(index).with(
            "status",
            "Terima kasih atas partisipasi Anda dalam Survei Kepuasan Masyarakat BAPPERIDA Pringsewu.",
        ));
    }

    // Active WAF Payload Inspection (XSS / Script / SQLi / SSTI Blocking)
    for val in [
        form.respondent_name.as_str(),
        form.occupation.as_str(),
        form.service_type.as_str(),
        form.feedback.as_deref().unwrap_or(""),
    ] {
        if let Some(attack) = security::detect_malicious_payload(val) {
            security::record_blocked_attack(&request, "survei_ikm", attack, val).await;
            laravel::validation::invalid!(
                feedback => "Masukan ditolak oleh sistem keamanan karena mengandung kode skrip atau karakter berbahaya. Mohon tulis menggunakan teks biasa."
            );
        }
    }

    let name = {
        let cleaned = security::strict_sanitize_plain(&form.respondent_name, 100);
        if cleaned.is_empty() {
            "Warga Pringsewu".to_owned()
        } else {
            cleaned
        }
    };
    let gender = if form.gender.trim().eq_ignore_ascii_case("P") {
        "P"
    } else {
        "L"
    };
    let age_group = security::strict_sanitize_plain(&form.age_group, 20);
    let education = security::strict_sanitize_plain(&form.education, 30);
    let occupation = security::strict_sanitize_plain(&form.occupation, 60);
    let service_type = security::strict_sanitize_plain(&form.service_type, 120);

    let u1 = form.u1_persyaratan.clamp(1, 4);
    let u2 = form.u2_prosedur.clamp(1, 4);
    let u3 = form.u3_waktu.clamp(1, 4);
    let u4 = form.u4_biaya.clamp(1, 4);
    let u5 = form.u5_produk.clamp(1, 4);
    let u6 = form.u6_kompetensi.clamp(1, 4);
    let u7 = form.u7_perilaku.clamp(1, 4);
    let u8 = form.u8_pengaduan.clamp(1, 4);
    let u9 = form.u9_sarana.clamp(1, 4);

    let avg = f64::from(u1 + u2 + u3 + u4 + u5 + u6 + u7 + u8 + u9) / 9.0;
    let ikm = (avg * 25.0 * 100.0).round() / 100.0;
    let feedback = form
        .feedback
        .as_deref()
        .map(|s| security::strict_sanitize_multiline(s, 1000))
        .filter(|s| !s.is_empty());

    let ip = Some(request.ip().to_string());
    let created = create!(IkmResponse {
        respondent_name: name.clone(),
        gender,
        age_group,
        education,
        occupation,
        service_type,
        u1_persyaratan: u1,
        u2_prosedur: u2,
        u3_waktu: u3,
        u4_biaya: u4,
        u5_produk: u5,
        u6_kompetensi: u6,
        u7_perilaku: u7,
        u8_pengaduan: u8,
        u9_sarana: u9,
        average_score: (avg * 100.0).round() / 100.0,
        ikm_score: ikm,
        feedback,
        survey_year: 2026,
        is_verified: true,
        ip_address: ip.clone(),
    })
    .await?;

    let user_agent = request.header("user-agent").map(|ua| {
        let s = ua.to_owned();
        if s.len() > 500 { s[..500].to_owned() } else { s }
    });
    ActivityLog::record(
        "ikm.submitted",
        format!("Responden \"{name}\" mengisi Survei IKM (Skor: {ikm})."),
        None,
        ip,
        user_agent,
        Some(json!({ "id": created.id, "ikm_score": ikm })),
    )
    .await;

    Ok(redirect!(index).with(
        "status",
        "Terima kasih! Penilaian Anda telah tersimpan dan langsung memperbarui Indeks Kepuasan Masyarakat.",
    ))
}

pub fn compute_summary(rows: &[IkmResponse]) -> serde_json::Value {
    let total = rows.len();
    if total == 0 {
        return json!({
            "total_respondents": 0,
            "ikm_score": 0.0,
            "grade": "-",
            "grade_label": "Belum Ada Data",
            "elements": [],
            "by_service": [],
            "by_gender": { "L": 0, "P": 0 },
        });
    }

    let n = total as f64;
    let avg_u = |f: fn(&IkmResponse) -> i32| -> f64 {
        let s: i32 = rows.iter().map(f).sum();
        ((f64::from(s) / n) * 100.0).round() / 100.0
    };

    let elements_raw: [(&str, &str, f64); 9] = [
        ("U1", "Persyaratan Pelayanan", avg_u(|r| r.u1_persyaratan)),
        ("U2", "Sistem, Mekanisme & Prosedur", avg_u(|r| r.u2_prosedur)),
        ("U3", "Waktu Penyelesaian", avg_u(|r| r.u3_waktu)),
        ("U4", "Biaya / Tarif Pelayanan", avg_u(|r| r.u4_biaya)),
        ("U5", "Produk Spesifikasi Jenis Pelayanan", avg_u(|r| r.u5_produk)),
        ("U6", "Kompetensi Pelaksana", avg_u(|r| r.u6_kompetensi)),
        ("U7", "Perilaku Pelaksana", avg_u(|r| r.u7_perilaku)),
        ("U8", "Penanganan Pengaduan, Saran & Masukan", avg_u(|r| r.u8_pengaduan)),
        ("U9", "Sarana dan Prasarana", avg_u(|r| r.u9_sarana)),
    ];

    let elements: Vec<serde_json::Value> = elements_raw
        .iter()
        .map(|(code, label, nrr)| {
            let conv = (nrr * 25.0 * 10.0).round() / 10.0;
            json!({
                "code": code,
                "label": label,
                "nrr": nrr,
                "score": conv,
            })
        })
        .collect();

    let total_ikm = rows.iter().map(|r| r.ikm_score).sum::<f64>() / n;
    let ikm_score = (total_ikm * 100.0).round() / 100.0;

    let (grade, grade_label) = if ikm_score >= 88.31 {
        ("A", "Sangat Baik")
    } else if ikm_score >= 76.61 {
        ("B", "Baik")
    } else if ikm_score >= 65.00 {
        ("C", "Kurang Baik")
    } else {
        ("D", "Tidak Baik")
    };

    let male = rows.iter().filter(|r| r.gender == "L").count();
    let female = total - male;

    let mut svc_counts: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for r in rows {
        *svc_counts.entry(r.service_type.clone()).or_insert(0) += 1;
    }
    let by_service: Vec<serde_json::Value> = svc_counts
        .into_iter()
        .map(|(service, count)| json!({ "service": service, "count": count }))
        .collect();

    json!({
        "total_respondents": total,
        "ikm_score": ikm_score,
        "grade": grade,
        "grade_label": grade_label,
        "elements": elements,
        "by_service": by_service,
        "by_gender": { "L": male, "P": female },
    })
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

fn sanitize_body(raw: &str, max_len: usize) -> String {
    raw.replace('\0', "")
        .replace('<', "")
        .replace('>', "")
        .trim()
        .chars()
        .take(max_len)
        .collect()
}
