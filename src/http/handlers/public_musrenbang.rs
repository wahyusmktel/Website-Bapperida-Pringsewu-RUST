use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{GisDistrict, MusrenbangProposal, SiteSetting};

/// Hitung apakah periode pengajuan RKPD sedang terbuka (cek saklar manual + rentang tanggal WIB)
pub fn is_musrenbang_window_open(settings: &SiteSetting) -> bool {
    if !settings.show_musrenbang_submission {
        return false;
    }

    // Waktu sekarang dalam WIB (UTC+7), format lexicographical "YYYY-MM-DDTHH:MM"
    let now_ts: laravel::time::Timestamp = laravel::now().into();
    let wib_secs = now_ts.as_second() + 7 * 3600;
    let now_wib = format_unix_to_local_iso(wib_secs);

    if let Some(ref open_at) = settings.musrenbang_open_at {
        let o = open_at.trim();
        if !o.is_empty() && now_wib.as_str() < o {
            return false;
        }
    }

    if let Some(ref close_at) = settings.musrenbang_close_at {
        let c = close_at.trim();
        if !c.is_empty() && now_wib.as_str() > c {
            return false;
        }
    }

    true
}

fn format_unix_to_local_iso(secs: i64) -> String {
    // Civil date conversion from Unix timestamp (Howard Hinnant algorithm)
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let hour = rem / 3600;
    let minute = (rem % 3600) / 60;

    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };

    format!("{year:04}-{m:02}-{d:02}T{hour:02}:{minute:02}")
}

/// API Resmi Wilayah 9 Kecamatan & 131 Pekon/Kelurahan Kabupaten Pringsewu (Kemendagri 18.10)
pub async fn villages_api(request: Request) -> laravel::Result<Json<serde_json::Value>> {
    let raw = tokio::fs::read_to_string("public/data/pringsewu_villages.json")
        .await
        .unwrap_or_else(|_| "[]".to_owned());
    let parsed: serde_json::Value = serde_json::from_str(&raw).unwrap_or_else(|_| json!([]));

    let kec_param = request.uri().query().and_then(|qs| {
        qs.split('&').find_map(|pair| {
            let (k, v) = pair.split_once('=')?;
            if k == "kecamatan" {
                Some(v.replace("%20", " ").replace('+', " "))
            } else {
                None
            }
        })
    });

    if let Some(kec_query) = kec_param {
        let q = kec_query.trim().to_ascii_lowercase().replace(' ', "");
        if let Some(arr) = parsed.as_array() {
            for item in arr {
                let nm = item
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_ascii_lowercase()
                    .replace(' ', "");
                if nm == q {
                    return Ok(Json(json!({
                        "kecamatan": item.get("name"),
                        "villages": item.get("villages").cloned().unwrap_or_else(|| json!([])),
                    })));
                }
            }
        }
        return Ok(Json(json!({ "kecamatan": kec_query, "villages": [] })));
    }

    Ok(Json(json!({ "districts": parsed })))
}

pub async fn index() -> laravel::Result<Page> {
    MusrenbangProposal::seed_defaults_if_empty().await?;
    GisDistrict::seed_defaults_if_empty().await?;
    let settings = SiteSetting::current_or_seed().await?;
    let is_open = is_musrenbang_window_open(&settings);

    let raw_proposals = MusrenbangProposal::query()
        .filter(MusrenbangProposal::deleted_at.is_null())
        .order_by(MusrenbangProposal::created_at.desc())
        .get()
        .await?;

    let districts = GisDistrict::query()
        .filter(GisDistrict::deleted_at.is_null())
        .order_by(GisDistrict::name.asc())
        .get()
        .await?;

    let proposals: Vec<serde_json::Value> = raw_proposals
        .iter()
        .map(|p| {
            json!({
                "id": p.id,
                "ticket_code": p.ticket_code,
                "planning_year": p.planning_year,
                "stage_level": p.stage_level,
                "district_name": p.district_name,
                "village_name": p.village_name,
                "sector": p.sector,
                "title": p.title,
                "location_detail": p.location_detail,
                "volume_unit": p.volume_unit,
                "estimated_budget": p.estimated_budget,
                "description": p.description,
                "proposer_name": p.proposer_name,
                "proposer_role": p.proposer_role,
                "photo_path": p.photo_path,
                "proposal_pdf_path": p.proposal_pdf_path,
                "latitude": p.latitude,
                "longitude": p.longitude,
                "target_opd": p.target_opd,
                "status": p.status,
                "verifier_notes": p.verifier_notes,
                "created_at": p.created_at,
            })
        })
        .collect();

    Ok(inertia::render(
        "Public/EMusrenbang",
        props! {
            proposals,
            districts,
            musrenbangWindow => json!({
                "is_open": is_open,
                "manual_enabled": settings.show_musrenbang_submission,
                "planning_year": settings.musrenbang_planning_year,
                "open_at": settings.musrenbang_open_at,
                "close_at": settings.musrenbang_close_at,
            }),
        },
    ))
}
