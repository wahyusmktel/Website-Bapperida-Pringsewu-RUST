use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::http::{Response, header};
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use serde::Serialize;
use serde_json::json;

use crate::models::{ActivityLog, SearchLog, User};

#[derive(Debug, Clone, Serialize)]
pub struct KeywordStat {
    pub keyword: String,
    pub count: usize,
    pub avg_results: f64,
    pub zero_hits: usize,
    pub last_searched_at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DailySearchPoint {
    pub date: String,
    pub count: usize,
}

pub async fn index() -> laravel::Result<Page> {
    let logs = SearchLog::query()
        .filter(SearchLog::deleted_at.is_null())
        .order_by(SearchLog::created_at.desc())
        .get()
        .await?;

    let (kpi, top_keywords, zero_keywords, daily_trend) = compute_analytics(&logs);

    let recent_logs: Vec<serde_json::Value> = logs
        .iter()
        .take(250)
        .map(|l| {
            json!({
                "id": l.id,
                "query": l.search_query,
                "normalized_query": l.normalized_query,
                "results_count": l.results_count,
                "search_source": l.search_source,
                "ip_address": l.ip_address.clone().unwrap_or_else(|| "-".to_owned()),
                "location_label": l.location_label,
                "device_type": l.device_type,
                "user_agent": l.user_agent.clone().unwrap_or_else(|| "-".to_owned()),
                "created_at": l.created_at.to_string(),
            })
        })
        .collect();

    Ok(inertia::render(
        "Admin/Sistem/AuditPencarian",
        props! {
            kpi,
            top_keywords,
            zero_keywords,
            daily_trend,
            logs => recent_logs,
        },
    ))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut search_log: SearchLog,
    request: Request,
) -> laravel::Result<Redirect> {
    if search_log.deleted_at.is_some() {
        laravel::abort!(404);
    }
    let id = search_log.id;
    let q = search_log.search_query.clone();

    update!(search_log {
        deleted_at: Some(laravel::now()),
        updated_by: Some(user.id),
    })
    .await?;

    let ip = Some(request.ip().to_string());
    let ua = request.header("user-agent").map(|s| s.chars().take(500).collect());
    ActivityLog::record(
        "search_audit.deleted",
        format!("Menghapus (soft-delete) log audit pencarian \"{q}\"."),
        Some(user.id),
        ip,
        ua,
        Some(json!({ "id": id })),
    )
    .await;

    Ok(redirect!(index).with("status", "Log pencarian berhasil dihapus."))
}

pub async fn export_excel(
    Authenticated(user): Authenticated<User>,
    request: Request,
) -> laravel::Result<Response> {
    let logs = SearchLog::query()
        .filter(SearchLog::deleted_at.is_null())
        .order_by(SearchLog::created_at.desc())
        .get()
        .await?;

    let (kpi, top_keywords, zero_keywords, _daily) = compute_analytics(&logs);
    let generated_at = laravel::now().to_string();
    let xml = build_styled_excel_workbook(&logs, &kpi, &top_keywords, &zero_keywords, &generated_at);

    let ip = Some(request.ip().to_string());
    let ua = request.header("user-agent").map(|s| s.chars().take(500).collect());
    ActivityLog::record(
        "search_audit.exported_excel",
        format!(
            "Mengekspor laporan Excel Audit Pencarian ISO ({} baris log).",
            logs.len()
        ),
        Some(user.id),
        ip,
        ua,
        Some(json!({ "total_rows": logs.len() })),
    )
    .await;

    let mut res = Response::new(xml);
    res.headers_mut().insert(
        header::CONTENT_TYPE,
        "application/vnd.ms-excel; charset=utf-8".parse().unwrap(),
    );
    res.headers_mut().insert(
        header::CONTENT_DISPOSITION,
        "attachment; filename=\"Audit_Pencarian_ISO_BAPPERIDA_Pringsewu.xls\""
            .parse()
            .unwrap(),
    );
    Ok(res)
}

fn compute_analytics(
    logs: &[SearchLog],
) -> (
    serde_json::Value,
    Vec<KeywordStat>,
    Vec<KeywordStat>,
    Vec<DailySearchPoint>,
) {
    let total = logs.len();
    let mut zero_result_count = 0usize;
    let mut mobile_count = 0usize;
    let mut desktop_count = 0usize;
    let mut full_page_count = 0usize;
    let mut live_search_count = 0usize;

    // key: normalized_query -> (display_label, count, sum_results, zero_hits, latest_ts)
    let mut kw_map: HashMap<String, (String, usize, i64, usize, String)> = HashMap::new();
    let mut daily_map: HashMap<String, usize> = HashMap::new();

    for l in logs {
        if l.results_count == 0 {
            zero_result_count += 1;
        }
        if l.device_type == "Mobile" || l.device_type == "Tablet" {
            mobile_count += 1;
        } else {
            desktop_count += 1;
        }
        if l.search_source == "live_search" {
            live_search_count += 1;
        } else {
            full_page_count += 1;
        }

        let ts_str = l.created_at.to_string();
        let day_key = ts_str.chars().take(10).collect::<String>();
        *daily_map.entry(day_key).or_insert(0) += 1;

        let entry = kw_map
            .entry(l.normalized_query.clone())
            .or_insert_with(|| (l.search_query.clone(), 0, 0, 0, ts_str.clone()));
        entry.1 += 1;
        entry.2 += l.results_count as i64;
        if l.results_count == 0 {
            entry.3 += 1;
        }
    }

    let unique_queries = kw_map.len();
    let zero_result_rate = if total > 0 {
        ((zero_result_count as f64 / total as f64) * 1000.0).round() / 10.0
    } else {
        0.0
    };
    let mobile_percent = if total > 0 {
        ((mobile_count as f64 / total as f64) * 1000.0).round() / 10.0
    } else {
        0.0
    };
    let desktop_percent = if total > 0 {
        ((desktop_count as f64 / total as f64) * 1000.0).round() / 10.0
    } else {
        0.0
    };

    let mut all_kw: Vec<KeywordStat> = kw_map
        .into_values()
        .map(|(keyword, count, sum_res, zero_hits, last_searched_at)| KeywordStat {
            keyword,
            count,
            avg_results: ((sum_res as f64 / count as f64) * 10.0).round() / 10.0,
            zero_hits,
            last_searched_at,
        })
        .collect();

    all_kw.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.keyword.cmp(&b.keyword)));
    let top_keywords: Vec<KeywordStat> = all_kw.iter().take(15).cloned().collect();

    let mut zero_keywords: Vec<KeywordStat> = all_kw
        .into_iter()
        .filter(|k| k.zero_hits > 0)
        .collect();
    zero_keywords.sort_by(|a, b| b.zero_hits.cmp(&a.zero_hits).then_with(|| a.keyword.cmp(&b.keyword)));
    zero_keywords.truncate(12);

    let mut daily_trend: Vec<DailySearchPoint> = daily_map
        .into_iter()
        .map(|(date, count)| DailySearchPoint { date, count })
        .collect();
    daily_trend.sort_by(|a, b| a.date.cmp(&b.date));
    if daily_trend.len() > 14 {
        daily_trend = daily_trend.split_off(daily_trend.len() - 14);
    }

    let kpi = json!({
        "total_searches": total,
        "unique_queries": unique_queries,
        "zero_result_count": zero_result_count,
        "zero_result_rate": zero_result_rate,
        "mobile_percent": mobile_percent,
        "desktop_percent": desktop_percent,
        "full_page_count": full_page_count,
        "live_search_count": live_search_count,
    });

    (kpi, top_keywords, zero_keywords, daily_trend)
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn build_styled_excel_workbook(
    logs: &[SearchLog],
    kpi: &serde_json::Value,
    top_keywords: &[KeywordStat],
    zero_keywords: &[KeywordStat],
    generated_at: &str,
) -> String {
    let mut xml = String::with_capacity(32 * 1024);
    xml.push_str(
        r##"<?xml version="1.0" encoding="UTF-8"?>
<?mso-application progid="Excel.Sheet"?>
<Workbook xmlns="urn:schemas-microsoft-com:office:spreadsheet"
 xmlns:o="urn:schemas-microsoft-com:office:office"
 xmlns:x="urn:schemas-microsoft-com:office:excel"
 xmlns:ss="urn:schemas-microsoft-com:office:spreadsheet">
 <DocumentProperties xmlns="urn:schemas-microsoft-com:office:office">
  <Title>Laporan Audit &amp; Analisa Pencarian Portal BAPPERIDA Kabupaten Pringsewu</Title>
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
  <Style ss:ID="BadgeWarn">
   <Alignment ss:Horizontal="Center" ss:Vertical="Center"/>
   <Font ss:FontName="Calibri" ss:Size="10" ss:Bold="1" ss:Color="#991B1B"/>
   <Interior ss:Color="#FEE2E2" ss:Pattern="Solid"/>
   <Borders>
    <Border ss:Position="Bottom" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#FECACA"/>
   </Borders>
  </Style>
  <Style ss:ID="BadgeOk">
   <Alignment ss:Horizontal="Center" ss:Vertical="Center"/>
   <Font ss:FontName="Calibri" ss:Size="10" ss:Bold="1" ss:Color="#024425"/>
   <Interior ss:Color="#D1FAE5" ss:Pattern="Solid"/>
   <Borders>
    <Border ss:Position="Bottom" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#A7F3D0"/>
   </Borders>
  </Style>
 </Styles>
"##,
    );

    // ================= SHEET 1: RINGKASAN ISO =================
    xml.push_str(
        r#" <Worksheet ss:Name="Ringkasan Audit ISO">
  <Table>
   <Column ss:Width="260"/>
   <Column ss:Width="160"/>
   <Column ss:Width="340"/>
   <Row ss:Height="30">
    <Cell ss:MergeAcross="2" ss:StyleID="BannerTitle"><Data ss:Type="String">LAPORAN AUDIT &amp; ANALISA PENCARIAN PORTAL — BAPPERIDA KABUPATEN PRINGSEWU</Data></Cell>
   </Row>
   <Row ss:Height="20">
    <Cell ss:MergeAcross="2" ss:StyleID="BannerSub"><Data ss:Type="String">Standar Audit IT ISO • Diekspor pada: "#,
    );
    xml.push_str(&xml_escape(generated_at));
    xml.push_str(
        r#"</Data></Cell>
   </Row>
   <Row ss:Height="10"/>
   <Row ss:Height="24">
    <Cell ss:StyleID="TableHeader"><Data ss:Type="String">Indikator Kinerja Pencarian</Data></Cell>
    <Cell ss:StyleID="TableHeader"><Data ss:Type="String">Nilai</Data></Cell>
    <Cell ss:StyleID="TableHeader"><Data ss:Type="String">Keterangan Analisa</Data></Cell>
   </Row>
"#,
    );

    let summary_rows = [
        (
            "Total Aktivitas Pencarian",
            kpi["total_searches"].to_string(),
            "Seluruh query pencarian pengunjung (Live Search & Halaman Penuh)",
        ),
        (
            "Jumlah Kata Kunci Unik",
            kpi["unique_queries"].to_string(),
            "Ragam topik dan istilah berbeda yang dicari masyarakat",
        ),
        (
            "Pencarian Tanpa Hasil (Zero-Result)",
            format!("{} ({}%)", kpi["zero_result_count"], kpi["zero_result_rate"]),
            "Indikator kebutuhan konten baru (Content Gap) bagi tim redaksi",
        ),
        (
            "Pencarian Halaman Penuh (/pencarian)",
            kpi["full_page_count"].to_string(),
            "Pengunjung yang menekan Enter / tombol Cari Data / Lihat Semua",
        ),
        (
            "Pencarian Live Search (/api/pencarian)",
            kpi["live_search_count"].to_string(),
            "Preview pencarian instan langsung dari kotak pencarian Beranda",
        ),
        (
            "Proporsi Perangkat Mobile / Tablet",
            format!("{}%", kpi["mobile_percent"]),
            "Pengunjung yang mengakses pencarian melalui ponsel/tablet",
        ),
        (
            "Proporsi Perangkat Desktop",
            format!("{}%", kpi["desktop_percent"]),
            "Pengunjung yang mengakses pencarian melalui komputer/laptop",
        ),
    ];

    for (idx, (label, val, note)) in summary_rows.iter().enumerate() {
        let st = if idx % 2 == 1 { "CellAlt" } else { "Cell" };
        let stc = if idx % 2 == 1 { "CellCenterAlt" } else { "CellCenter" };
        xml.push_str(&format!(
            "   <Row ss:Height=\"22\"><Cell ss:StyleID=\"{st}\"><Data ss:Type=\"String\">{}</Data></Cell><Cell ss:StyleID=\"{stc}\"><Data ss:Type=\"String\">{}</Data></Cell><Cell ss:StyleID=\"{st}\"><Data ss:Type=\"String\">{}</Data></Cell></Row>\n",
            xml_escape(label),
            xml_escape(val),
            xml_escape(note),
        ));
    }
    xml.push_str("  </Table>\n </Worksheet>\n");

    // ================= SHEET 2: ANALISA KATA KUNCI =================
    xml.push_str(
        r#" <Worksheet ss:Name="Analisa Kata Kunci">
  <Table>
   <Column ss:Width="50"/>
   <Column ss:Width="240"/>
   <Column ss:Width="110"/>
   <Column ss:Width="110"/>
   <Column ss:Width="130"/>
   <Column ss:Width="180"/>
   <Row ss:Height="28">
    <Cell ss:MergeAcross="5" ss:StyleID="BannerTitle"><Data ss:Type="String">TOP KATA KUNCI PALING BANYAK DICARI &amp; ANALISA KEBUTUHAN KONTEN</Data></Cell>
   </Row>
   <Row ss:Height="10"/>
   <Row ss:Height="24">
    <Cell ss:StyleID="TableHeader"><Data ss:Type="String">No</Data></Cell>
    <Cell ss:StyleID="TableHeader"><Data ss:Type="String">Kata Kunci Pencarian</Data></Cell>
    <Cell ss:StyleID="TableHeader"><Data ss:Type="String">Frekuensi</Data></Cell>
    <Cell ss:StyleID="TableHeader"><Data ss:Type="String">Rata-rata Hasil</Data></Cell>
    <Cell ss:StyleID="TableHeader"><Data ss:Type="String">Status Konten</Data></Cell>
    <Cell ss:StyleID="TableHeader"><Data ss:Type="String">Terakhir Dicari</Data></Cell>
   </Row>
"#,
    );

    for (idx, kw) in top_keywords.iter().enumerate() {
        let st = if idx % 2 == 1 { "CellAlt" } else { "Cell" };
        let stc = if idx % 2 == 1 { "CellCenterAlt" } else { "CellCenter" };
        let (status_lbl, badge_st) = if kw.avg_results < 1.0 {
            ("Perlu Konten (0 Hasil)", "BadgeWarn")
        } else {
            ("Tersedia", "BadgeOk")
        };
        xml.push_str(&format!(
            "   <Row ss:Height=\"22\"><Cell ss:StyleID=\"{stc}\"><Data ss:Type=\"Number\">{}</Data></Cell><Cell ss:StyleID=\"{st}\"><Data ss:Type=\"String\">{}</Data></Cell><Cell ss:StyleID=\"{stc}\"><Data ss:Type=\"Number\">{}</Data></Cell><Cell ss:StyleID=\"{stc}\"><Data ss:Type=\"Number\">{}</Data></Cell><Cell ss:StyleID=\"{badge_st}\"><Data ss:Type=\"String\">{status_lbl}</Data></Cell><Cell ss:StyleID=\"{stc}\"><Data ss:Type=\"String\">{}</Data></Cell></Row>\n",
            idx + 1,
            xml_escape(&kw.keyword),
            kw.count,
            kw.avg_results,
            xml_escape(&kw.last_searched_at),
        ));
    }

    if !zero_keywords.is_empty() {
        xml.push_str("   <Row ss:Height=\"14\"/>\n   <Row ss:Height=\"24\"><Cell ss:MergeAcross=\"5\" ss:StyleID=\"SectionTitle\"><Data ss:Type=\"String\">DAFTAR PENCARIAN TANPA HASIL (CONTENT GAP — REKOMENDASI PUBLIKASI BARU)</Data></Cell></Row>\n");
        for (idx, kw) in zero_keywords.iter().enumerate() {
            let st = if idx % 2 == 1 { "CellAlt" } else { "Cell" };
            let stc = if idx % 2 == 1 { "CellCenterAlt" } else { "CellCenter" };
            xml.push_str(&format!(
                "   <Row ss:Height=\"22\"><Cell ss:StyleID=\"{stc}\"><Data ss:Type=\"Number\">{}</Data></Cell><Cell ss:StyleID=\"{st}\"><Data ss:Type=\"String\">{}</Data></Cell><Cell ss:StyleID=\"{stc}\"><Data ss:Type=\"Number\">{}</Data></Cell><Cell ss:StyleID=\"{stc}\"><Data ss:Type=\"Number\">0</Data></Cell><Cell ss:StyleID=\"BadgeWarn\"><Data ss:Type=\"String\">Belum Tersedia</Data></Cell><Cell ss:StyleID=\"{stc}\"><Data ss:Type=\"String\">{}</Data></Cell></Row>\n",
                idx + 1,
                xml_escape(&kw.keyword),
                kw.zero_hits,
                xml_escape(&kw.last_searched_at),
            ));
        }
    }
    xml.push_str("  </Table>\n </Worksheet>\n");

    // ================= SHEET 3: LOG AUDIT LENGKAP =================
    xml.push_str(
        r#" <Worksheet ss:Name="Log Audit Lengkap">
  <Table>
   <Column ss:Width="45"/>
   <Column ss:Width="155"/>
   <Column ss:Width="210"/>
   <Column ss:Width="105"/>
   <Column ss:Width="85"/>
   <Column ss:Width="115"/>
   <Column ss:Width="210"/>
   <Column ss:Width="90"/>
   <Column ss:Width="260"/>
   <Row ss:Height="28">
    <Cell ss:MergeAcross="8" ss:StyleID="BannerTitle"><Data ss:Type="String">RIWAYAT LOG AUDIT PENCARIAN PENGUNJUNG (ISO AUDIT TRAIL)</Data></Cell>
   </Row>
   <Row ss:Height="10"/>
   <Row ss:Height="24">
    <Cell ss:StyleID="TableHeader"><Data ss:Type="String">No</Data></Cell>
    <Cell ss:StyleID="TableHeader"><Data ss:Type="String">Tanggal &amp; Waktu</Data></Cell>
    <Cell ss:StyleID="TableHeader"><Data ss:Type="String">Kata Kunci (Query)</Data></Cell>
    <Cell ss:StyleID="TableHeader"><Data ss:Type="String">Sumber</Data></Cell>
    <Cell ss:StyleID="TableHeader"><Data ss:Type="String">Jumlah Hasil</Data></Cell>
    <Cell ss:StyleID="TableHeader"><Data ss:Type="String">IP Address</Data></Cell>
    <Cell ss:StyleID="TableHeader"><Data ss:Type="String">Lokasi IP</Data></Cell>
    <Cell ss:StyleID="TableHeader"><Data ss:Type="String">Perangkat</Data></Cell>
    <Cell ss:StyleID="TableHeader"><Data ss:Type="String">User Agent</Data></Cell>
   </Row>
"#,
    );

    for (idx, l) in logs.iter().enumerate() {
        let st = if idx % 2 == 1 { "CellAlt" } else { "Cell" };
        let stc = if idx % 2 == 1 { "CellCenterAlt" } else { "CellCenter" };
        let src_lbl = if l.search_source == "live_search" {
            "Live Search"
        } else {
            "Halaman Penuh"
        };
        let res_style = if l.results_count == 0 { "BadgeWarn" } else { stc };
        xml.push_str(&format!(
            "   <Row ss:Height=\"21\"><Cell ss:StyleID=\"{stc}\"><Data ss:Type=\"Number\">{}</Data></Cell><Cell ss:StyleID=\"{stc}\"><Data ss:Type=\"String\">{}</Data></Cell><Cell ss:StyleID=\"{st}\"><Data ss:Type=\"String\">{}</Data></Cell><Cell ss:StyleID=\"{stc}\"><Data ss:Type=\"String\">{src_lbl}</Data></Cell><Cell ss:StyleID=\"{res_style}\"><Data ss:Type=\"Number\">{}</Data></Cell><Cell ss:StyleID=\"{stc}\"><Data ss:Type=\"String\">{}</Data></Cell><Cell ss:StyleID=\"{st}\"><Data ss:Type=\"String\">{}</Data></Cell><Cell ss:StyleID=\"{stc}\"><Data ss:Type=\"String\">{}</Data></Cell><Cell ss:StyleID=\"{st}\"><Data ss:Type=\"String\">{}</Data></Cell></Row>\n",
            idx + 1,
            xml_escape(&l.created_at.to_string()),
            xml_escape(&l.search_query),
            l.results_count,
            xml_escape(l.ip_address.as_deref().unwrap_or("-")),
            xml_escape(&l.location_label),
            xml_escape(&l.device_type),
            xml_escape(l.user_agent.as_deref().unwrap_or("-")),
        ));
    }

    xml.push_str("  </Table>\n </Worksheet>\n</Workbook>\n");
    xml
}
