use std::collections::{HashMap, HashSet};

use laravel::auth::Authenticated;
use laravel::http::{Response, header};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{ActivityLog, User};

#[laravel::query]
#[derive(Default)]
pub struct AuditQueryParams {
    #[serde(default)]
    pub q: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub date_from: Option<String>,
    #[serde(default)]
    pub date_to: Option<String>,
    #[serde(default)]
    pub page: Option<usize>,
    #[serde(default)]
    pub per_page: Option<usize>,
}

#[derive(Debug, Clone)]
struct AuditFilter {
    q: String,
    category: String,
    date_from: String,
    date_to: String,
    page: usize,
    per_page: usize,
}

async fn parse_filters(request: &Request) -> AuditFilter {
    let raw = request
        .query::<AuditQueryParams>()
        .await
        .unwrap_or_default();

    let q = raw
        .q
        .unwrap_or_default()
        .trim()
        .chars()
        .take(120)
        .collect::<String>();
    let raw_cat = raw.category.unwrap_or_else(|| "all".to_owned());
    let category = match raw_cat.trim() {
        "security" | "auth" | "users" | "services" | "content" => raw_cat.trim().to_owned(),
        _ => "all".to_owned(),
    };
    let date_from = raw
        .date_from
        .unwrap_or_default()
        .trim()
        .chars()
        .take(10)
        .collect::<String>();
    let date_to = raw
        .date_to
        .unwrap_or_default()
        .trim()
        .chars()
        .take(10)
        .collect::<String>();
    let page = raw.page.unwrap_or(1).max(1);
    let per_page = raw.per_page.unwrap_or(20).clamp(10, 100);

    AuditFilter {
        q,
        category,
        date_from,
        date_to,
        page,
        per_page,
    }
}

fn classify_risk(action: &str) -> (&'static str, &'static str) {
    let a = action.to_ascii_lowercase();
    if a.contains("failed")
        || a.contains("locked")
        || a.contains("bot")
        || a.contains("forbidden")
        || a.contains("blocked")
        || a.contains("denied")
        || a.contains("bypass")
        || a.contains("honeypot")
    {
        ("Tinggi", "security")
    } else if a.contains("deleted")
        || a.contains("reset_password")
        || a.contains("password")
        || a.contains("exported")
    {
        ("Sedang", "security")
    } else if a.contains("login") || a.contains("logout") || a.contains("auth") {
        ("Normal", "auth")
    } else if a.contains("user.") || a.contains("profile.") || a.contains("account.") {
        ("Normal", "users")
    } else if a.contains("musrenbang")
        || a.contains("sppg")
        || a.contains("ticket")
        || a.contains("ikm")
    {
        ("Normal", "services")
    } else {
        ("Normal", "content")
    }
}

fn matches_category(action: &str, category: &str) -> bool {
    if category == "all" {
        return true;
    }
    let (risk, cat) = classify_risk(action);
    match category {
        "security" => risk == "Tinggi" || risk == "Sedang" || cat == "security",
        "auth" => cat == "auth",
        "users" => cat == "users",
        "services" => cat == "services",
        "content" => cat == "content",
        _ => true,
    }
}

fn format_wib_timestamp(ts: &str) -> String {
    // Timestamp string format from laravel-rust: YYYY-MM-DDTHH:MM:SS... (UTC/local)
    // Tampilkan format Indonesia yang mudah dibaca di Excel & tabel
    let cleaned = ts.trim().replace('T', " ");
    let base = cleaned.split('.').next().unwrap_or(&cleaned);
    let base = base.trim_end_matches('Z');
    if base.len() >= 19 {
        let date_part = &base[0..10];
        let time_part = &base[11..19];
        let parts: Vec<&str> = date_part.split('-').collect();
        if parts.len() == 3 {
            let month = match parts[1] {
                "01" => "Jan",
                "02" => "Feb",
                "03" => "Mar",
                "04" => "Apr",
                "05" => "Mei",
                "06" => "Jun",
                "07" => "Jul",
                "08" => "Agu",
                "09" => "Sep",
                "10" => "Okt",
                "11" => "Nov",
                "12" => "Des",
                other => other,
            };
            return format!("{} {} {} {} WIB", parts[2], month, parts[0], time_part);
        }
    }
    base.to_owned()
}

fn extract_iso_date(ts: &str) -> &str {
    if ts.len() >= 10 { &ts[0..10] } else { ts }
}

pub async fn index(request: Request) -> laravel::Result<Page> {
    let filter = parse_filters(&request).await;

    let all_logs = ActivityLog::query()
        .filter(ActivityLog::deleted_at.is_null())
        .order_by(ActivityLog::created_at.desc())
        .get()
        .await?;

    let users = User::query().get().await?;
    let user_map: HashMap<String, (String, String, String)> = users
        .into_iter()
        .map(|u| (u.id.to_string(), (u.name, u.email, u.role)))
        .collect();

    let total_all = all_logs.len();
    let mut security_alerts = 0usize;
    let mut auth_events = 0usize;
    let mut unique_ips: HashSet<String> = HashSet::new();
    let today_str = extract_iso_date(&laravel::now().to_string()).to_owned();
    let mut today_count = 0usize;

    for log in &all_logs {
        let (risk, cat) = classify_risk(&log.action);
        if risk == "Tinggi" {
            security_alerts += 1;
        }
        if cat == "auth" {
            auth_events += 1;
        }
        if let Some(ip) = log.ip_address.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            unique_ips.insert(ip.to_owned());
        }
        if extract_iso_date(&log.created_at.to_string()) == today_str {
            today_count += 1;
        }
    }

    let q_lower = filter.q.to_ascii_lowercase();
    let filtered: Vec<&ActivityLog> = all_logs
        .iter()
        .filter(|log| {
            if !matches_category(&log.action, &filter.category) {
                return false;
            }
            let ts_str = log.created_at.to_string();
            let d = extract_iso_date(&ts_str);
            if !filter.date_from.is_empty() && d < filter.date_from.as_str() {
                return false;
            }
            if !filter.date_to.is_empty() && d > filter.date_to.as_str() {
                return false;
            }
            if !q_lower.is_empty() {
                let actor_match = log
                    .user_id
                    .map(|uid| uid.to_string())
                    .and_then(|uid| user_map.get(&uid))
                    .map(|(n, e, r)| {
                        n.to_ascii_lowercase().contains(&q_lower)
                            || e.to_ascii_lowercase().contains(&q_lower)
                            || r.to_ascii_lowercase().contains(&q_lower)
                    })
                    .unwrap_or(false);
                let text_match = log.action.to_ascii_lowercase().contains(&q_lower)
                    || log.description.to_ascii_lowercase().contains(&q_lower)
                    || log
                        .ip_address
                        .as_deref()
                        .unwrap_or("")
                        .to_ascii_lowercase()
                        .contains(&q_lower);
                if !actor_match && !text_match {
                    return false;
                }
            }
            true
        })
        .collect();

    let total_filtered = filtered.len();
    let last_page = ((total_filtered + filter.per_page - 1) / filter.per_page).max(1);
    let current_page = filter.page.min(last_page);
    let offset = (current_page - 1) * filter.per_page;

    let page_items: Vec<serde_json::Value> = filtered
        .iter()
        .skip(offset)
        .take(filter.per_page)
        .map(|log| {
            let (risk_level, category_tag) = classify_risk(&log.action);
            let actor = log
                .user_id
                .map(|uid| uid.to_string())
                .and_then(|uid| user_map.get(&uid));
            let (actor_name, actor_email, actor_role) = match actor {
                Some((n, e, r)) => (n.clone(), e.clone(), r.clone()),
                None => ("Sistem / Anonim".to_owned(), "-".to_owned(), "system".to_owned()),
            };

            json!({
                "id": log.id,
                "action": log.action,
                "risk_level": risk_level,
                "category": category_tag,
                "description": log.description,
                "actor_name": actor_name,
                "actor_email": actor_email,
                "actor_role": actor_role,
                "ip_address": log.ip_address.clone().unwrap_or_else(|| "-".to_owned()),
                "user_agent": log.user_agent.clone().unwrap_or_else(|| "-".to_owned()),
                "properties": log.properties,
                "created_at": log.created_at.to_string(),
            })
        })
        .collect();

    let from_num = if total_filtered == 0 { 0 } else { offset + 1 };
    let to_num = (offset + page_items.len()).min(total_filtered);

    Ok(inertia::render(
        "Admin/Sistem/AuditTrail",
        props! {
            logs => page_items,
            pagination => json!({
                "current_page": current_page,
                "last_page": last_page,
                "per_page": filter.per_page,
                "total": total_filtered,
                "from": from_num,
                "to": to_num,
            }),
            filters => json!({
                "q": filter.q,
                "category": filter.category,
                "date_from": filter.date_from,
                "date_to": filter.date_to,
                "per_page": filter.per_page,
            }),
            kpi => json!({
                "total_logs": total_all,
                "filtered_count": total_filtered,
                "security_alerts": security_alerts,
                "auth_events": auth_events,
                "unique_ips": unique_ips.len(),
                "today_count": today_count,
            }),
        },
    ))
}

pub async fn export_excel(
    Authenticated(user): Authenticated<User>,
    request: Request,
) -> laravel::Result<Response> {
    let filter = parse_filters(&request).await;

    let all_logs = ActivityLog::query()
        .filter(ActivityLog::deleted_at.is_null())
        .order_by(ActivityLog::created_at.desc())
        .get()
        .await?;

    let users = User::query().get().await?;
    let user_map: HashMap<String, (String, String, String)> = users
        .into_iter()
        .map(|u| (u.id.to_string(), (u.name, u.email, u.role)))
        .collect();

    let q_lower = filter.q.to_ascii_lowercase();
    let filtered: Vec<&ActivityLog> = all_logs
        .iter()
        .filter(|log| {
            if !matches_category(&log.action, &filter.category) {
                return false;
            }
            let ts_str = log.created_at.to_string();
            let d = extract_iso_date(&ts_str);
            if !filter.date_from.is_empty() && d < filter.date_from.as_str() {
                return false;
            }
            if !filter.date_to.is_empty() && d > filter.date_to.as_str() {
                return false;
            }
            if !q_lower.is_empty() {
                let actor_match = log
                    .user_id
                    .map(|uid| uid.to_string())
                    .and_then(|uid| user_map.get(&uid))
                    .map(|(n, e, r)| {
                        n.to_ascii_lowercase().contains(&q_lower)
                            || e.to_ascii_lowercase().contains(&q_lower)
                            || r.to_ascii_lowercase().contains(&q_lower)
                    })
                    .unwrap_or(false);
                let text_match = log.action.to_ascii_lowercase().contains(&q_lower)
                    || log.description.to_ascii_lowercase().contains(&q_lower)
                    || log
                        .ip_address
                        .as_deref()
                        .unwrap_or("")
                        .to_ascii_lowercase()
                        .contains(&q_lower);
                if !actor_match && !text_match {
                    return false;
                }
            }
            true
        })
        .collect();

    let generated_at = format_wib_timestamp(&laravel::now().to_string());
    let xml = build_audit_excel_workbook(&filtered, &user_map, &user.name, &filter, &generated_at);

    let ip = Some(request.ip().to_string());
    let ua = request.header("user-agent").map(|s| s.chars().take(500).collect());
    ActivityLog::record(
        "audit_trail.exported_excel",
        format!(
            "Mengekspor laporan Excel Audit Trail Keamanan ISO ({} baris log).",
            filtered.len()
        ),
        Some(user.id),
        ip,
        ua,
        Some(json!({
            "exported_rows": filtered.len(),
            "category": filter.category,
            "date_from": filter.date_from,
            "date_to": filter.date_to,
        })),
    )
    .await;

    let mut res = Response::new(xml);
    res.headers_mut().insert(
        header::CONTENT_TYPE,
        "application/vnd.ms-excel; charset=utf-8".parse().unwrap(),
    );
    res.headers_mut().insert(
        header::CONTENT_DISPOSITION,
        "attachment; filename=\"Audit_Trail_Keamanan_ISO_BAPPERIDA_Pringsewu.xls\""
            .parse()
            .unwrap(),
    );
    Ok(res)
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn build_audit_excel_workbook(
    logs: &[&ActivityLog],
    user_map: &HashMap<String, (String, String, String)>,
    auditor_name: &str,
    filter: &AuditFilter,
    generated_at: &str,
) -> String {
    let total = logs.len();
    let mut high_risk = 0usize;
    let mut med_risk = 0usize;
    let mut normal_risk = 0usize;
    let mut unique_ips: HashSet<String> = HashSet::new();
    let mut action_counts: HashMap<String, (usize, &'static str)> = HashMap::new();

    for log in logs {
        let (risk, _) = classify_risk(&log.action);
        match risk {
            "Tinggi" => high_risk += 1,
            "Sedang" => med_risk += 1,
            _ => normal_risk += 1,
        }
        if let Some(ip) = log.ip_address.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            unique_ips.insert(ip.to_owned());
        }
        let entry = action_counts.entry(log.action.clone()).or_insert((0, risk));
        entry.0 += 1;
    }

    let mut top_actions: Vec<(String, usize, &'static str)> = action_counts
        .into_iter()
        .map(|(k, (c, r))| (k, c, r))
        .collect();
    top_actions.sort_by(|a, b| b.1.cmp(&a.1));
    top_actions.truncate(20);

    let filter_summary = format!(
        "Kategori: {} | Tanggal: {} s/d {} | Pencarian: {}",
        filter.category,
        if filter.date_from.is_empty() { "Semua" } else { &filter.date_from },
        if filter.date_to.is_empty() { "Semua" } else { &filter.date_to },
        if filter.q.is_empty() { "-" } else { &filter.q },
    );

    let mut xml = String::with_capacity(64 * 1024);
    xml.push_str(
        r##"<?xml version="1.0" encoding="UTF-8"?>
<?mso-application progid="Excel.Sheet"?>
<Workbook xmlns="urn:schemas-microsoft-com:office:spreadsheet"
 xmlns:o="urn:schemas-microsoft-com:office:office"
 xmlns:x="urn:schemas-microsoft-com:office:excel"
 xmlns:ss="urn:schemas-microsoft-com:office:spreadsheet">
 <DocumentProperties xmlns="urn:schemas-microsoft-com:office:office">
  <Title>Laporan Audit Trail Keamanan ISO - BAPPERIDA Kabupaten Pringsewu</Title>
  <Author>BAPPERIDA Kabupaten Pringsewu</Author>
 </DocumentProperties>
 <Styles>
  <Style ss:ID="Default" ss:Name="Normal">
   <Alignment ss:Vertical="Center"/>
   <Font ss:FontName="Calibri" ss:Size="10" ss:Color="#1E293B"/>
  </Style>
  <Style ss:ID="BannerTitle">
   <Alignment ss:Horizontal="Left" ss:Vertical="Center"/>
   <Font ss:FontName="Calibri" ss:Size="14" ss:Bold="1" ss:Color="#FFFFFF"/>
   <Interior ss:Color="#024425" ss:Pattern="Solid"/>
  </Style>
  <Style ss:ID="BannerSub">
   <Alignment ss:Horizontal="Left" ss:Vertical="Center"/>
   <Font ss:FontName="Calibri" ss:Size="10" ss:Italic="1" ss:Color="#D1FAE5"/>
   <Interior ss:Color="#024425" ss:Pattern="Solid"/>
  </Style>
  <Style ss:ID="SectionTitle">
   <Alignment ss:Horizontal="Left" ss:Vertical="Center"/>
   <Font ss:FontName="Calibri" ss:Size="11" ss:Bold="1" ss:Color="#024425"/>
   <Interior ss:Color="#ECFDF5" ss:Pattern="Solid"/>
   <Borders>
    <Border ss:Position="Bottom" ss:LineStyle="Continuous" ss:Weight="2" ss:Color="#006C3A"/>
   </Borders>
  </Style>
  <Style ss:ID="TableHeader">
   <Alignment ss:Horizontal="Center" ss:Vertical="Center" ss:WrapText="1"/>
   <Font ss:FontName="Calibri" ss:Size="10" ss:Bold="1" ss:Color="#FFFFFF"/>
   <Interior ss:Color="#006C3A" ss:Pattern="Solid"/>
   <Borders>
    <Border ss:Position="Bottom" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#024425"/>
    <Border ss:Position="Left" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#024425"/>
    <Border ss:Position="Right" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#024425"/>
    <Border ss:Position="Top" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#024425"/>
   </Borders>
  </Style>
  <Style ss:ID="Cell">
   <Alignment ss:Vertical="Center" ss:WrapText="1"/>
   <Borders>
    <Border ss:Position="Bottom" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#E2E8F0"/>
    <Border ss:Position="Left" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#E2E8F0"/>
    <Border ss:Position="Right" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#E2E8F0"/>
   </Borders>
  </Style>
  <Style ss:ID="CellAlt">
   <Alignment ss:Vertical="Center" ss:WrapText="1"/>
   <Interior ss:Color="#F8FAFC" ss:Pattern="Solid"/>
   <Borders>
    <Border ss:Position="Bottom" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#E2E8F0"/>
    <Border ss:Position="Left" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#E2E8F0"/>
    <Border ss:Position="Right" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#E2E8F0"/>
   </Borders>
  </Style>
  <Style ss:ID="CellCenter">
   <Alignment ss:Horizontal="Center" ss:Vertical="Center"/>
   <Borders>
    <Border ss:Position="Bottom" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#E2E8F0"/>
    <Border ss:Position="Left" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#E2E8F0"/>
    <Border ss:Position="Right" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#E2E8F0"/>
   </Borders>
  </Style>
  <Style ss:ID="CellCenterAlt">
   <Alignment ss:Horizontal="Center" ss:Vertical="Center"/>
   <Interior ss:Color="#F8FAFC" ss:Pattern="Solid"/>
   <Borders>
    <Border ss:Position="Bottom" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#E2E8F0"/>
    <Border ss:Position="Left" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#E2E8F0"/>
    <Border ss:Position="Right" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#E2E8F0"/>
   </Borders>
  </Style>
  <Style ss:ID="RiskHigh">
   <Alignment ss:Horizontal="Center" ss:Vertical="Center"/>
   <Font ss:FontName="Calibri" ss:Size="10" ss:Bold="1" ss:Color="#991B1B"/>
   <Interior ss:Color="#FEE2E2" ss:Pattern="Solid"/>
   <Borders>
    <Border ss:Position="Bottom" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#FECACA"/>
    <Border ss:Position="Left" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#FECACA"/>
    <Border ss:Position="Right" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#FECACA"/>
   </Borders>
  </Style>
  <Style ss:ID="RiskMed">
   <Alignment ss:Horizontal="Center" ss:Vertical="Center"/>
   <Font ss:FontName="Calibri" ss:Size="10" ss:Bold="1" ss:Color="#92400E"/>
   <Interior ss:Color="#FEF3C7" ss:Pattern="Solid"/>
   <Borders>
    <Border ss:Position="Bottom" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#FDE68A"/>
    <Border ss:Position="Left" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#FDE68A"/>
    <Border ss:Position="Right" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#FDE68A"/>
   </Borders>
  </Style>
  <Style ss:ID="RiskNormal">
   <Alignment ss:Horizontal="Center" ss:Vertical="Center"/>
   <Font ss:FontName="Calibri" ss:Size="10" ss:Bold="1" ss:Color="#024425"/>
   <Interior ss:Color="#D1FAE5" ss:Pattern="Solid"/>
   <Borders>
    <Border ss:Position="Bottom" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#A7F3D0"/>
    <Border ss:Position="Left" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#A7F3D0"/>
    <Border ss:Position="Right" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#A7F3D0"/>
   </Borders>
  </Style>
 </Styles>
"##,
    );

    // =========================================================================
    // SHEET 1: RINGKASAN AUDIT KEAMANAN ISO
    // =========================================================================
    xml.push_str(
        r##" <Worksheet ss:Name="Ringkasan Audit Keamanan">
  <Table>
   <Column ss:Width="38"/>
   <Column ss:Width="260"/>
   <Column ss:Width="130"/>
   <Column ss:Width="130"/>
   <Column ss:Width="260"/>
"##,
    );

    xml.push_str(&format!(
        r##"   <Row ss:Height="28">
    <Cell ss:MergeAcross="4" ss:StyleID="BannerTitle"><Data ss:Type="String">LAPORAN AUDIT TRAIL KEAMANAN SISTEM (ISO 27001 / SPBE) — BAPPERIDA KABUPATEN PRINGSEWU</Data></Cell>
   </Row>
   <Row ss:Height="20">
    <Cell ss:MergeAcross="4" ss:StyleID="BannerSub"><Data ss:Type="String">Dicetak oleh: {} | Waktu Cetak: {} | {}</Data></Cell>
   </Row>
   <Row ss:Height="10"/>
   <Row ss:Height="24">
    <Cell ss:MergeAcross="4" ss:StyleID="SectionTitle"><Data ss:Type="String">A. RINGKASAN EKSEKUTIF LOG KEAMANAN</Data></Cell>
   </Row>
   <Row ss:Height="22">
    <Cell ss:StyleID="TableHeader"><Data ss:Type="String">No</Data></Cell>
    <Cell ss:StyleID="TableHeader"><Data ss:Type="String">Indikator Audit Keamanan</Data></Cell>
    <Cell ss:StyleID="TableHeader"><Data ss:Type="String">Jumlah</Data></Cell>
    <Cell ss:StyleID="TableHeader"><Data ss:Type="String">Klasifikasi</Data></Cell>
    <Cell ss:StyleID="TableHeader"><Data ss:Type="String">Keterangan Analisa</Data></Cell>
   </Row>
   <Row ss:Height="20">
    <Cell ss:StyleID="CellCenter"><Data ss:Type="Number">1</Data></Cell>
    <Cell ss:StyleID="Cell"><Data ss:Type="String">Total Catatan Log Diekspor</Data></Cell>
    <Cell ss:StyleID="CellCenter"><Data ss:Type="Number">{}</Data></Cell>
    <Cell ss:StyleID="RiskNormal"><Data ss:Type="String">Terverifikasi</Data></Cell>
    <Cell ss:StyleID="Cell"><Data ss:Type="String">Seluruh jejak aktivitas sistem sesuai filter aktif</Data></Cell>
   </Row>
   <Row ss:Height="20">
    <Cell ss:StyleID="CellCenterAlt"><Data ss:Type="Number">2</Data></Cell>
    <Cell ss:StyleID="CellAlt"><Data ss:Type="String">Peringatan Keamanan Risiko Tinggi</Data></Cell>
    <Cell ss:StyleID="CellCenterAlt"><Data ss:Type="Number">{}</Data></Cell>
    <Cell ss:StyleID="RiskHigh"><Data ss:Type="String">Tinggi</Data></Cell>
    <Cell ss:StyleID="CellAlt"><Data ss:Type="String">Gagal login, brute-force lock, bot/honeypot, atau percobaan akses 403</Data></Cell>
   </Row>
   <Row ss:Height="20">
    <Cell ss:StyleID="CellCenter"><Data ss:Type="Number">3</Data></Cell>
    <Cell ss:StyleID="Cell"><Data ss:Type="String">Aktivitas Sensitif Risiko Sedang</Data></Cell>
    <Cell ss:StyleID="CellCenter"><Data ss:Type="Number">{}</Data></Cell>
    <Cell ss:StyleID="RiskMed"><Data ss:Type="String">Sedang</Data></Cell>
    <Cell ss:StyleID="Cell"><Data ss:Type="String">Penghapusan data, reset kata sandi, atau ekspor laporan Excel</Data></Cell>
   </Row>
   <Row ss:Height="20">
    <Cell ss:StyleID="CellCenterAlt"><Data ss:Type="Number">4</Data></Cell>
    <Cell ss:StyleID="CellAlt"><Data ss:Type="String">Aktivitas Operasional Normal</Data></Cell>
    <Cell ss:StyleID="CellCenterAlt"><Data ss:Type="Number">{}</Data></Cell>
    <Cell ss:StyleID="RiskNormal"><Data ss:Type="String">Normal</Data></Cell>
    <Cell ss:StyleID="CellAlt"><Data ss:Type="String">Login sah, pembaruan konten, verifikasi layanan &amp; profil</Data></Cell>
   </Row>
   <Row ss:Height="20">
    <Cell ss:StyleID="CellCenter"><Data ss:Type="Number">5</Data></Cell>
    <Cell ss:StyleID="Cell"><Data ss:Type="String">Alamat IP Unik Tercatat</Data></Cell>
    <Cell ss:StyleID="CellCenter"><Data ss:Type="Number">{}</Data></Cell>
    <Cell ss:StyleID="RiskNormal"><Data ss:Type="String">Jaringan</Data></Cell>
    <Cell ss:StyleID="Cell"><Data ss:Type="String">Jumlah alamat IP berbeda yang berinteraksi dengan sistem</Data></Cell>
   </Row>
   <Row ss:Height="12"/>
   <Row ss:Height="24">
    <Cell ss:MergeAcross="4" ss:StyleID="SectionTitle"><Data ss:Type="String">B. TOP 20 JENIS AKSI SISTEM TERBANYAK</Data></Cell>
   </Row>
   <Row ss:Height="22">
    <Cell ss:StyleID="TableHeader"><Data ss:Type="String">No</Data></Cell>
    <Cell ss:StyleID="TableHeader"><Data ss:Type="String">Kode Aksi</Data></Cell>
    <Cell ss:StyleID="TableHeader"><Data ss:Type="String">Frekuensi</Data></Cell>
    <Cell ss:StyleID="TableHeader"><Data ss:Type="String">Tingkat Risiko</Data></Cell>
    <Cell ss:StyleID="TableHeader"><Data ss:Type="String">Proporsi (%)</Data></Cell>
   </Row>
"##,
        xml_escape(auditor_name),
        xml_escape(generated_at),
        xml_escape(&filter_summary),
        total,
        high_risk,
        med_risk,
        normal_risk,
        unique_ips.len(),
    ));

    for (idx, (act, cnt, risk)) in top_actions.iter().enumerate() {
        let alt = idx % 2 == 1;
        let c_cell = if alt { "CellAlt" } else { "Cell" };
        let c_center = if alt { "CellCenterAlt" } else { "CellCenter" };
        let r_style = match *risk {
            "Tinggi" => "RiskHigh",
            "Sedang" => "RiskMed",
            _ => "RiskNormal",
        };
        let pct = if total > 0 {
            format!("{:.1}%", (*cnt as f64 / total as f64) * 100.0)
        } else {
            "0.0%".to_owned()
        };
        xml.push_str(&format!(
            r##"   <Row ss:Height="20">
    <Cell ss:StyleID="{c_center}"><Data ss:Type="Number">{}</Data></Cell>
    <Cell ss:StyleID="{c_cell}"><Data ss:Type="String">{}</Data></Cell>
    <Cell ss:StyleID="{c_center}"><Data ss:Type="Number">{}</Data></Cell>
    <Cell ss:StyleID="{r_style}"><Data ss:Type="String">{}</Data></Cell>
    <Cell ss:StyleID="{c_center}"><Data ss:Type="String">{}</Data></Cell>
   </Row>
"##,
            idx + 1,
            xml_escape(act),
            cnt,
            risk,
            pct,
        ));
    }

    xml.push_str("  </Table>\n </Worksheet>\n");

    // =========================================================================
    // SHEET 2: LOG AUDIT TRAIL LENGKAP
    // =========================================================================
    xml.push_str(
        r##" <Worksheet ss:Name="Log Audit Trail Lengkap">
  <Table>
   <Column ss:Width="36"/>
   <Column ss:Width="145"/>
   <Column ss:Width="78"/>
   <Column ss:Width="155"/>
   <Column ss:Width="150"/>
   <Column ss:Width="175"/>
   <Column ss:Width="105"/>
   <Column ss:Width="280"/>
   <Column ss:Width="110"/>
   <Column ss:Width="200"/>
   <Column ss:Width="210"/>
"##,
    );

    xml.push_str(&format!(
        r##"   <Row ss:Height="28">
    <Cell ss:MergeAcross="10" ss:StyleID="BannerTitle"><Data ss:Type="String">LOG AUDIT TRAIL LENGKAP — PORTAL RESMI BAPPERIDA KABUPATEN PRINGSEWU</Data></Cell>
   </Row>
   <Row ss:Height="20">
    <Cell ss:MergeAcross="10" ss:StyleID="BannerSub"><Data ss:Type="String">Total: {} baris | Waktu Cetak: {} | {}</Data></Cell>
   </Row>
   <Row ss:Height="24">
    <Cell ss:StyleID="TableHeader"><Data ss:Type="String">No</Data></Cell>
    <Cell ss:StyleID="TableHeader"><Data ss:Type="String">Waktu (WIB)</Data></Cell>
    <Cell ss:StyleID="TableHeader"><Data ss:Type="String">Risiko</Data></Cell>
    <Cell ss:StyleID="TableHeader"><Data ss:Type="String">Kode Aksi</Data></Cell>
    <Cell ss:StyleID="TableHeader"><Data ss:Type="String">Nama Aktor</Data></Cell>
    <Cell ss:StyleID="TableHeader"><Data ss:Type="String">Email Aktor</Data></Cell>
    <Cell ss:StyleID="TableHeader"><Data ss:Type="String">Role</Data></Cell>
    <Cell ss:StyleID="TableHeader"><Data ss:Type="String">Deskripsi Aktivitas</Data></Cell>
    <Cell ss:StyleID="TableHeader"><Data ss:Type="String">IP Address</Data></Cell>
    <Cell ss:StyleID="TableHeader"><Data ss:Type="String">User-Agent / Perangkat</Data></Cell>
    <Cell ss:StyleID="TableHeader"><Data ss:Type="String">Metadata (JSON)</Data></Cell>
   </Row>
"##,
        total,
        xml_escape(generated_at),
        xml_escape(&filter_summary),
    ));

    for (idx, log) in logs.iter().enumerate() {
        let alt = idx % 2 == 1;
        let c_cell = if alt { "CellAlt" } else { "Cell" };
        let c_center = if alt { "CellCenterAlt" } else { "CellCenter" };
        let (risk, _) = classify_risk(&log.action);
        let r_style = match risk {
            "Tinggi" => "RiskHigh",
            "Sedang" => "RiskMed",
            _ => "RiskNormal",
        };
        let actor = log
            .user_id
            .map(|uid| uid.to_string())
            .and_then(|uid| user_map.get(&uid));
        let (actor_name, actor_email, actor_role) = match actor {
            Some((n, e, r)) => (n.as_str(), e.as_str(), r.as_str()),
            None => ("Sistem / Anonim", "-", "system"),
        };
        let time_wib = format_wib_timestamp(&log.created_at.to_string());
        let ip = log.ip_address.as_deref().unwrap_or("-");
        let ua = log.user_agent.as_deref().unwrap_or("-");
        let props_str = log
            .properties
            .as_ref()
            .map(|v| v.to_string())
            .unwrap_or_else(|| "-".to_owned());

        xml.push_str(&format!(
            r##"   <Row ss:Height="22">
    <Cell ss:StyleID="{c_center}"><Data ss:Type="Number">{}</Data></Cell>
    <Cell ss:StyleID="{c_center}"><Data ss:Type="String">{}</Data></Cell>
    <Cell ss:StyleID="{r_style}"><Data ss:Type="String">{}</Data></Cell>
    <Cell ss:StyleID="{c_cell}"><Data ss:Type="String">{}</Data></Cell>
    <Cell ss:StyleID="{c_cell}"><Data ss:Type="String">{}</Data></Cell>
    <Cell ss:StyleID="{c_cell}"><Data ss:Type="String">{}</Data></Cell>
    <Cell ss:StyleID="{c_center}"><Data ss:Type="String">{}</Data></Cell>
    <Cell ss:StyleID="{c_cell}"><Data ss:Type="String">{}</Data></Cell>
    <Cell ss:StyleID="{c_center}"><Data ss:Type="String">{}</Data></Cell>
    <Cell ss:StyleID="{c_cell}"><Data ss:Type="String">{}</Data></Cell>
    <Cell ss:StyleID="{c_cell}"><Data ss:Type="String">{}</Data></Cell>
   </Row>
"##,
            idx + 1,
            xml_escape(&time_wib),
            risk,
            xml_escape(&log.action),
            xml_escape(actor_name),
            xml_escape(actor_email),
            xml_escape(actor_role),
            xml_escape(&log.description),
            xml_escape(ip),
            xml_escape(&ua.chars().take(180).collect::<String>()),
            xml_escape(&props_str.chars().take(260).collect::<String>()),
        ));
    }

    xml.push_str("  </Table>\n </Worksheet>\n</Workbook>\n");
    xml
}
