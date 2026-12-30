use laravel::model::{create, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[model(table = "sppg_audits")]
pub struct SppgAudit {
    pub id: Uuid,
    pub inspection_number: Option<String>,
    pub inspection_date: String,
    pub sppg_id_code: String,
    pub sppg_name: String,
    #[default]
    pub sppg_type: String,
    pub district_name: String,
    pub village_name: Option<String>,
    pub address: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub owner_user_id: Option<Uuid>,
    pub inspector_name: String,
    #[default]
    pub beneficiary_count: i32,
    #[default]
    pub assessment_mode: String,
    pub indicators_json: String,
    #[default]
    pub score_legalitas_sdm: f64,
    #[default]
    pub score_keamanan_pangan: f64,
    #[default]
    pub score_lahan_keselamatan: f64,
    #[default]
    pub total_score: f64,
    #[default]
    pub grade: String,
    #[default]
    pub recommendation: String,
    pub recommendation_reason: Option<String>,
    #[default]
    pub workflow_status: String,
    pub kecamatan_verifier_name: Option<String>,
    pub kecamatan_verified_at: Option<String>,
    pub kecamatan_notes: Option<String>,
    pub kabupaten_verifier_name: Option<String>,
    pub kabupaten_verified_at: Option<String>,
    pub kabupaten_notes: Option<String>,
    pub satgas_leader_name: Option<String>,
    #[default]
    pub audit_version: i32,
    #[default]
    pub is_latest: bool,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

/// 14 Indikator Resmi BGN RI (Total 100%)
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SppgIndicators {
    // 01. Legalitas Dokumen (12%)
    #[serde(default)]
    pub has_slhs: bool,
    #[serde(default)]
    pub slhs_expiry_date: String,
    #[serde(default)]
    pub has_halal: bool,
    #[serde(default)]
    pub halal_expiry_date: String,

    // 02. Staff di SPPG (5%)
    #[serde(default)]
    pub head_present: bool,
    #[serde(default)]
    pub head_name: String,
    #[serde(default)]
    pub head_phone: String,
    #[serde(default)]
    pub nutritionist_status: String, // ada_gizi | ada_tekpang | tidak_ada
    #[serde(default)]
    pub nutritionist_name: String,
    #[serde(default)]
    pub finance_present: bool,
    #[serde(default)]
    pub finance_name: String,

    // 03. Chef (6%)
    #[serde(default)]
    pub chef_present: bool,
    #[serde(default)]
    pub chef_name: String,
    #[serde(default)]
    pub chef_has_experience: bool,
    #[serde(default)]
    pub chef_paklaring_number: String,

    // 04. Air Minum (7%) & 05. Air Masak (9%)
    #[serde(default)]
    pub drinking_water_source: String, // ro | galon | pdam | sumur
    #[serde(default)]
    pub cooking_water_source: String, // ro | galon | pdam | sumur

    // 06. Rantai Dingin (11%)
    #[serde(default)]
    pub chiller_unit_count: i32,
    #[serde(default)]
    pub chiller_temp_celsius: Option<f64>,
    #[serde(default)]
    pub chiller_status: String, // optimal_le_5 | above_5 | not_working
    #[serde(default)]
    pub freezer_unit_count: i32,
    #[serde(default)]
    pub freezer_temp_celsius: Option<f64>,
    #[serde(default)]
    pub freezer_status: String, // optimal_le_minus18 | above_minus18 | not_working

    // 07. Kompor (4%)
    #[serde(default)]
    pub stove_high_pressure_count: i32,
    #[serde(default)]
    pub stove_low_pressure_count: i32,
    #[serde(default)]
    pub stove_all_working: bool,

    // 08. Sanitasi Dasar (12%)
    #[serde(default)]
    pub sink_persiapan: bool,
    #[serde(default)]
    pub sink_pemorsian: bool,
    #[serde(default)]
    pub sink_pengolahan: bool,
    #[serde(default)]
    pub sink_kamar_mandi: bool,
    #[serde(default)]
    pub sink_jalan_masuk: bool,
    #[serde(default)]
    pub ipal_functioning: bool,
    #[serde(default)]
    pub grease_trap_functioning: bool,

    // 09. APAR (5%)
    #[serde(default)]
    pub apar_available: bool,
    #[serde(default)]
    pub apar_is_valid: bool,
    #[serde(default)]
    pub apar_expiry_date: String,

    // 10. Label Ompreng (3%)
    #[serde(default)]
    pub label_has_time_limit: bool,
    #[serde(default)]
    pub label_has_no_takeaway: bool,

    // 11. Luasan SPPG (7%)
    #[serde(default)]
    pub land_area_sqm: f64,
    #[serde(default)]
    pub building_area_sqm: f64,
    #[serde(default)]
    pub area_compliance: String, // sesuai | di_bawah_standar | tidak_sesuai

    // 12. Gudang Kering & Basah (8%)
    #[serde(default)]
    pub rack_dry_material: String, // stainless | besi_plastik | lainnya
    #[serde(default)]
    pub pallet_dry_material: String,
    #[serde(default)]
    pub rack_wet_material: String,
    #[serde(default)]
    pub pallet_wet_material: String,

    // 13. Video Alur Produksi (8%)
    #[serde(default)]
    pub production_flow_status: String, // sesuai_tanpa_catatan | sesuai_dengan_catatan | tidak_sesuai | tidak_ada
    #[serde(default)]
    pub production_flow_video_url: String,

    // 14. CCTV & Internet (3%)
    #[serde(default)]
    pub cctv_all_critical_points: bool,
    #[serde(default)]
    pub cctv_unit_count: i32,
    #[serde(default)]
    pub internet_speed_test_available: bool,
    #[serde(default)]
    pub internet_download_mbps: f64,

    // Foto Dokumentasi Wajib per 14 Indikator ("01" .. "14")
    #[serde(default)]
    pub evidence_photos: std::collections::BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SppgScoreBreakdown {
    pub ind_01_legalitas: f64,
    pub ind_02_staff: f64,
    pub ind_03_chef: f64,
    pub ind_04_air_minum: f64,
    pub ind_05_air_masak: f64,
    pub ind_06_rantai_dingin: f64,
    pub ind_07_kompor: f64,
    pub ind_08_sanitasi: f64,
    pub ind_09_apar: f64,
    pub ind_10_label: f64,
    pub ind_11_luasan: f64,
    pub ind_12_gudang: f64,
    pub ind_13_alur: f64,
    pub ind_14_cctv_net: f64,
    pub stove_ratio: f64,
    pub score_legalitas_sdm: f64,
    pub score_keamanan_pangan: f64,
    pub score_lahan_keselamatan: f64,
    pub total_score: f64,
    pub grade: &'static str,
    pub recommendation: &'static str,
}

pub fn calculate_bgn_scores(ind: &SppgIndicators, beneficiary_count: i32) -> SppgScoreBreakdown {
    // 01. Legalitas Dokumen (12%)
    let ind_01 = (if ind.has_slhs { 6.0 } else { 0.0 }) + (if ind.has_halal { 6.0 } else { 0.0 });

    // 02. Staff di SPPG (5%)
    let head = if ind.head_present { 2.0 } else { 0.0 };
    let nutri = match ind.nutritionist_status.as_str() {
        "ada_gizi" => 2.0,
        "ada_tekpang" => 1.0,
        _ => 0.0,
    };
    let fin = if ind.finance_present { 1.0 } else { 0.0 };
    let ind_02 = head + nutri + fin;

    // 03. Chef (6%)
    let ind_03 = (if ind.chef_present { 3.0 } else { 0.0 })
        + (if ind.chef_has_experience { 3.0 } else { 0.0 });

    // 04. Air Minum (7%)
    let ind_04 = match ind.drinking_water_source.as_str() {
        "ro" => 7.0,
        "galon" => 6.0,
        "pdam" => 4.0,
        _ => 0.0,
    };

    // 05. Air Masak (9%)
    let ind_05 = match ind.cooking_water_source.as_str() {
        "ro" => 9.0,
        "galon" => 8.0,
        "pdam" => 6.0,
        _ => 2.0,
    };

    // 06. Rantai Dingin (11%)
    let chiller = match ind.chiller_status.as_str() {
        "optimal_le_5" => 5.0,
        "above_5" => 3.0,
        _ => 0.0,
    };
    let freezer = match ind.freezer_status.as_str() {
        "optimal_le_minus18" => 6.0,
        "above_minus18" => 3.0,
        _ => 0.0,
    };
    let ind_06 = chiller + freezer;

    // 07. Kompor (4%)
    let working = (ind.stove_high_pressure_count.max(0) + ind.stove_low_pressure_count.max(0)) as f64;
    let pm = beneficiary_count.max(1) as f64;
    let stove_ratio = ((working * 450.0 / pm) * 100.0).round() / 100.0;
    let has_hp = ind.stove_high_pressure_count > 0;
    let ind_07 = if stove_ratio >= 1.0 {
        if ind.stove_all_working && has_hp {
            4.0
        } else if !ind.stove_all_working && has_hp {
            2.0
        } else if ind.stove_all_working && !has_hp {
            1.0
        } else {
            0.0
        }
    } else {
        0.0
    };

    // 08. Sanitasi Dasar (12%)
    let sinks = [
        ind.sink_persiapan,
        ind.sink_pemorsian,
        ind.sink_pengolahan,
        ind.sink_kamar_mandi,
        ind.sink_jalan_masuk,
    ]
    .iter()
    .filter(|&&b| b)
    .count() as f64;
    let sink_score = ((sinks * 1.2) * 100.0).round() / 100.0;
    let ind_08 = sink_score
        + (if ind.ipal_functioning { 4.0 } else { 0.0 })
        + (if ind.grease_trap_functioning { 2.0 } else { 0.0 });

    // 09. APAR (5%)
    let ind_09 = if ind.apar_available && ind.apar_is_valid {
        5.0
    } else {
        0.0
    };

    // 10. Label Ompreng (3%)
    let ind_10 = (if ind.label_has_time_limit { 1.5 } else { 0.0 })
        + (if ind.label_has_no_takeaway { 1.5 } else { 0.0 });

    // 11. Luasan SPPG (7%)
    let ind_11 = match ind.area_compliance.as_str() {
        "sesuai" => 7.0,
        "di_bawah_standar" => 3.0,
        _ => 0.0,
    };

    // 12. Gudang Kering & Basah (8%)
    let mat_score = |m: &str| match m {
        "stainless" => 2.0,
        "besi_plastik" => 1.75,
        _ => 0.0,
    };
    let ind_12 = mat_score(&ind.rack_dry_material)
        + mat_score(&ind.pallet_dry_material)
        + mat_score(&ind.rack_wet_material)
        + mat_score(&ind.pallet_wet_material);

    // 13. Video Alur Produksi (8%)
    let ind_13 = match ind.production_flow_status.as_str() {
        "sesuai_tanpa_catatan" => 8.0,
        "sesuai_dengan_catatan" => 6.0,
        "tidak_sesuai" => 4.0,
        _ => 0.0,
    };

    // 14. CCTV & Internet (3%)
    let ind_14 = (if ind.cctv_all_critical_points { 1.5 } else { 0.0 })
        + (if ind.internet_speed_test_available { 1.5 } else { 0.0 });

    let score_legalitas_sdm = round2(ind_01 + ind_02 + ind_03);
    let score_keamanan_pangan =
        round2(ind_04 + ind_05 + ind_06 + ind_07 + ind_08 + ind_10 + ind_12 + ind_13 + ind_14);
    let score_lahan_keselamatan = round2(ind_09 + ind_11);
    let total_score = round2((score_legalitas_sdm + score_keamanan_pangan + score_lahan_keselamatan).min(100.0));

    let (grade, recommendation) = if total_score >= 85.0 {
        ("Grade A", "layak_dilanjutkan")
    } else if total_score >= 70.0 {
        ("Grade B", "layak_dengan_perbaikan")
    } else {
        ("Grade D", "tidak_layak")
    };

    SppgScoreBreakdown {
        ind_01_legalitas: round2(ind_01),
        ind_02_staff: round2(ind_02),
        ind_03_chef: round2(ind_03),
        ind_04_air_minum: round2(ind_04),
        ind_05_air_masak: round2(ind_05),
        ind_06_rantai_dingin: round2(ind_06),
        ind_07_kompor: round2(ind_07),
        ind_08_sanitasi: round2(ind_08),
        ind_09_apar: round2(ind_09),
        ind_10_label: round2(ind_10),
        ind_11_luasan: round2(ind_11),
        ind_12_gudang: round2(ind_12),
        ind_13_alur: round2(ind_13),
        ind_14_cctv_net: round2(ind_14),
        stove_ratio,
        score_legalitas_sdm,
        score_keamanan_pangan,
        score_lahan_keselamatan,
        total_score,
        grade,
        recommendation,
    }
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

impl SppgAudit {
    pub async fn seed_defaults_if_empty() -> laravel::Result<()> {
        let count = Self::query()
            .filter(Self::deleted_at.is_null())
            .count()
            .await?;
        if count > 0 {
            return Ok(());
        }

        let seeds = vec![
            (
                "ST-SATGAS/PSW/2026/014",
                "2026-12-20",
                "18020101",
                "SPPG Sentra Dapur Mandiri Pringsewu Kota",
                "Mandiri",
                "Pringsewu",
                "Pringsewu Utara",
                "Jl. Jenderal Ahmad Yani No. 45, Pringsewu Utara",
                -5.3585,
                104.9744,
                "Ahmad Fadillah, S.Tr.Gz & Tim Satgas MBG",
                2500,
                "self_assessment",
                "published",
                Some("Camat Pringsewu"),
                Some("2026-12-22"),
                Some("Verifikasi lapangan sesuai dengan isian self-asesmen. Rantai dingin dan sanitasi optimal."),
                Some("Drs. Akhmad Pratama, M.Si."),
                Some("2026-12-24"),
                Some("Disetujui penuh dan diterbitkan sebagai SPPG rujukan Grade A Kabupaten Pringsewu."),
                SppgIndicators {
                    has_slhs: true,
                    slhs_expiry_date: "2028-06-30".to_owned(),
                    has_halal: true,
                    halal_expiry_date: "2028-12-31".to_owned(),
                    head_present: true,
                    head_name: "Bambang Sutejo, S.E.".to_owned(),
                    head_phone: "0812-7392-8192".to_owned(),
                    nutritionist_status: "ada_gizi".to_owned(),
                    nutritionist_name: "Siti Aminah, S.Gz.".to_owned(),
                    finance_present: true,
                    finance_name: "Dewi Rahmawati, A.Md.Ak.".to_owned(),
                    chef_present: true,
                    chef_name: "Chef Hardianto Saputra".to_owned(),
                    chef_has_experience: true,
                    chef_paklaring_number: "PKL-CHEF/HOTEL-BDL/2024-08".to_owned(),
                    drinking_water_source: "ro".to_owned(),
                    cooking_water_source: "ro".to_owned(),
                    chiller_unit_count: 2,
                    chiller_temp_celsius: Some(3.5),
                    chiller_status: "optimal_le_5".to_owned(),
                    freezer_unit_count: 2,
                    freezer_temp_celsius: Some(-20.0),
                    freezer_status: "optimal_le_minus18".to_owned(),
                    stove_high_pressure_count: 4,
                    stove_low_pressure_count: 3,
                    stove_all_working: true,
                    sink_persiapan: true,
                    sink_pemorsian: true,
                    sink_pengolahan: true,
                    sink_kamar_mandi: true,
                    sink_jalan_masuk: true,
                    ipal_functioning: true,
                    grease_trap_functioning: true,
                    apar_available: true,
                    apar_is_valid: true,
                    apar_expiry_date: "2027-10-30".to_owned(),
                    label_has_time_limit: true,
                    label_has_no_takeaway: true,
                    land_area_sqm: 450.0,
                    building_area_sqm: 280.0,
                    area_compliance: "sesuai".to_owned(),
                    rack_dry_material: "stainless".to_owned(),
                    pallet_dry_material: "stainless".to_owned(),
                    rack_wet_material: "stainless".to_owned(),
                    pallet_wet_material: "stainless".to_owned(),
                    production_flow_status: "sesuai_tanpa_catatan".to_owned(),
                    production_flow_video_url: "https://drive.google.com/file/d/sppg-pringsewu-flow".to_owned(),
                    cctv_all_critical_points: true,
                    cctv_unit_count: 12,
                    internet_speed_test_available: true,
                    internet_download_mbps: 85.5,
                    evidence_photos: Default::default(),
                },
            ),
            (
                "ST-SATGAS/PSW/2026/015",
                "2026-12-21",
                "18020202",
                "SPPG Sentra Gizi Sejahtera Gadingrejo",
                "BGN",
                "Gadingrejo",
                "Wonodadi",
                "Jl. Raya Gadingrejo Km. 4, Pekon Wonodadi",
                -5.3712,
                105.0325,
                "Operator Kecamatan Gadingrejo",
                1800,
                "kecamatan_direct_audit",
                "published",
                Some("Admin Kecamatan Gadingrejo"),
                Some("2026-12-23"),
                Some("Audit langsung oleh tim Kecamatan Gadingrejo. Perlu optimasi suhu freezer ke <= -18°C."),
                Some("Drs. Akhmad Pratama, M.Si."),
                Some("2026-12-25"),
                Some("Diterbitkan dengan kategori Grade A (90+%) dengan catatan pemantauan berkala suhu freezer."),
                SppgIndicators {
                    has_slhs: true,
                    slhs_expiry_date: "2027-08-30".to_owned(),
                    has_halal: true,
                    halal_expiry_date: "2028-02-28".to_owned(),
                    head_present: true,
                    head_name: "H. Suryadi, S.Sos.".to_owned(),
                    head_phone: "0821-9082-7361".to_owned(),
                    nutritionist_status: "ada_tekpang".to_owned(),
                    nutritionist_name: "Rina Marlina, S.T.P.".to_owned(),
                    finance_present: true,
                    finance_name: "Arif Wicaksono, S.E.".to_owned(),
                    chef_present: true,
                    chef_name: "Chef M. Yusuf Ansori".to_owned(),
                    chef_has_experience: true,
                    chef_paklaring_number: "PKL-RESTO-PSW/2025/11".to_owned(),
                    drinking_water_source: "galon".to_owned(),
                    cooking_water_source: "galon".to_owned(),
                    chiller_unit_count: 1,
                    chiller_temp_celsius: Some(4.2),
                    chiller_status: "optimal_le_5".to_owned(),
                    freezer_unit_count: 1,
                    freezer_temp_celsius: Some(-16.5),
                    freezer_status: "above_minus18".to_owned(),
                    stove_high_pressure_count: 3,
                    stove_low_pressure_count: 2,
                    stove_all_working: true,
                    sink_persiapan: true,
                    sink_pemorsian: true,
                    sink_pengolahan: true,
                    sink_kamar_mandi: true,
                    sink_jalan_masuk: true,
                    ipal_functioning: true,
                    grease_trap_functioning: true,
                    apar_available: true,
                    apar_is_valid: true,
                    apar_expiry_date: "2027-09-15".to_owned(),
                    label_has_time_limit: true,
                    label_has_no_takeaway: true,
                    land_area_sqm: 380.0,
                    building_area_sqm: 220.0,
                    area_compliance: "sesuai".to_owned(),
                    rack_dry_material: "stainless".to_owned(),
                    pallet_dry_material: "besi_plastik".to_owned(),
                    rack_wet_material: "stainless".to_owned(),
                    pallet_wet_material: "besi_plastik".to_owned(),
                    production_flow_status: "sesuai_dengan_catatan".to_owned(),
                    production_flow_video_url: "https://drive.google.com/file/d/sppg-gadingrejo-flow".to_owned(),
                    cctv_all_critical_points: true,
                    cctv_unit_count: 10,
                    internet_speed_test_available: true,
                    internet_download_mbps: 50.0,
                    evidence_photos: Default::default(),
                },
            ),
            (
                "ST-SATGAS/PSW/2026/016",
                "2026-12-22",
                "18020305",
                "SPPG Dapur Sehat Pagelaran",
                "BGN",
                "Pagelaran",
                "Patoman",
                "Jl. Lintas Barat Pekon Patoman, Kec. Pagelaran",
                -5.3420,
                104.9210,
                "Tim Monitoring Kecamatan Pagelaran",
                1500,
                "self_assessment",
                "published",
                Some("Admin Kecamatan Pagelaran"),
                Some("2026-12-24"),
                Some("Perlu melengkapi Sertifikat Halal BPJPH dan penambahan 1 unit wastafel jalan masuk."),
                Some("Drs. Akhmad Pratama, M.Si."),
                Some("2026-12-26"),
                Some("Layak beroperasi dengan catatan perbaikan minor dalam 30 hari kerja."),
                SppgIndicators {
                    has_slhs: true,
                    slhs_expiry_date: "2027-11-20".to_owned(),
                    has_halal: false,
                    halal_expiry_date: String::new(),
                    head_present: true,
                    head_name: "Dedi Kurniawan".to_owned(),
                    head_phone: "0852-6611-2209".to_owned(),
                    nutritionist_status: "ada_gizi".to_owned(),
                    nutritionist_name: "Nadia Putri, S.Gz.".to_owned(),
                    finance_present: true,
                    finance_name: "Lestari".to_owned(),
                    chef_present: true,
                    chef_name: "Chef Agus Santoso".to_owned(),
                    chef_has_experience: true,
                    chef_paklaring_number: "PKL-2024-PGL".to_owned(),
                    drinking_water_source: "galon".to_owned(),
                    cooking_water_source: "pdam".to_owned(),
                    chiller_unit_count: 1,
                    chiller_temp_celsius: Some(4.8),
                    chiller_status: "optimal_le_5".to_owned(),
                    freezer_unit_count: 1,
                    freezer_temp_celsius: Some(-18.5),
                    freezer_status: "optimal_le_minus18".to_owned(),
                    stove_high_pressure_count: 2,
                    stove_low_pressure_count: 2,
                    stove_all_working: true,
                    sink_persiapan: true,
                    sink_pemorsian: true,
                    sink_pengolahan: true,
                    sink_kamar_mandi: true,
                    sink_jalan_masuk: false,
                    ipal_functioning: true,
                    grease_trap_functioning: false,
                    apar_available: true,
                    apar_is_valid: true,
                    apar_expiry_date: "2027-07-01".to_owned(),
                    label_has_time_limit: true,
                    label_has_no_takeaway: true,
                    land_area_sqm: 310.0,
                    building_area_sqm: 190.0,
                    area_compliance: "di_bawah_standar".to_owned(),
                    rack_dry_material: "besi_plastik".to_owned(),
                    pallet_dry_material: "besi_plastik".to_owned(),
                    rack_wet_material: "besi_plastik".to_owned(),
                    pallet_wet_material: "besi_plastik".to_owned(),
                    production_flow_status: "sesuai_dengan_catatan".to_owned(),
                    production_flow_video_url: String::new(),
                    cctv_all_critical_points: true,
                    cctv_unit_count: 8,
                    internet_speed_test_available: true,
                    internet_download_mbps: 30.0,
                    evidence_photos: Default::default(),
                },
            ),
            (
                "ST-SATGAS/PSW/2026/017",
                "2026-12-26",
                "18020408",
                "SPPG Harapan Gizi Sukoharjo",
                "Mandiri",
                "Sukoharjo",
                "Sukoharjo III",
                "Jl. Raya Sukoharjo No. 18, Sukoharjo III",
                -5.3085,
                104.9880,
                "Pengelola SPPG Sukoharjo",
                1200,
                "self_assessment",
                "kecamatan_verified",
                Some("Admin Kecamatan Sukoharjo"),
                Some("2026-12-27"),
                Some("Sudah dicek lapangan oleh Kecamatan Sukoharjo, siap disetujui Kabupaten."),
                None,
                None,
                None,
                SppgIndicators {
                    has_slhs: true,
                    slhs_expiry_date: "2028-01-15".to_owned(),
                    has_halal: true,
                    halal_expiry_date: "2028-04-20".to_owned(),
                    head_present: true,
                    head_name: "Slamet Widodo".to_owned(),
                    head_phone: "0813-4421-9088".to_owned(),
                    nutritionist_status: "ada_gizi".to_owned(),
                    nutritionist_name: "Fitria Wulandari, S.Gz.".to_owned(),
                    finance_present: true,
                    finance_name: "Budi Hartono".to_owned(),
                    chef_present: true,
                    chef_name: "Chef Hendra".to_owned(),
                    chef_has_experience: true,
                    chef_paklaring_number: "PKL-SKH-2025".to_owned(),
                    drinking_water_source: "ro".to_owned(),
                    cooking_water_source: "galon".to_owned(),
                    chiller_unit_count: 1,
                    chiller_temp_celsius: Some(4.0),
                    chiller_status: "optimal_le_5".to_owned(),
                    freezer_unit_count: 1,
                    freezer_temp_celsius: Some(-19.0),
                    freezer_status: "optimal_le_minus18".to_owned(),
                    stove_high_pressure_count: 2,
                    stove_low_pressure_count: 2,
                    stove_all_working: true,
                    sink_persiapan: true,
                    sink_pemorsian: true,
                    sink_pengolahan: true,
                    sink_kamar_mandi: true,
                    sink_jalan_masuk: true,
                    ipal_functioning: true,
                    grease_trap_functioning: true,
                    apar_available: true,
                    apar_is_valid: true,
                    apar_expiry_date: "2027-12-01".to_owned(),
                    label_has_time_limit: true,
                    label_has_no_takeaway: true,
                    land_area_sqm: 360.0,
                    building_area_sqm: 210.0,
                    area_compliance: "sesuai".to_owned(),
                    rack_dry_material: "stainless".to_owned(),
                    pallet_dry_material: "stainless".to_owned(),
                    rack_wet_material: "besi_plastik".to_owned(),
                    pallet_wet_material: "besi_plastik".to_owned(),
                    production_flow_status: "sesuai_tanpa_catatan".to_owned(),
                    production_flow_video_url: String::new(),
                    cctv_all_critical_points: true,
                    cctv_unit_count: 10,
                    internet_speed_test_available: true,
                    internet_download_mbps: 45.0,
                    evidence_photos: Default::default(),
                },
            ),
            (
                "ST-SATGAS/PSW/2026/018",
                "2026-12-28",
                "18020209",
                "SPPG Dapur MBG Gadingrejo Timur",
                "Mandiri",
                "Gadingrejo",
                "Gadingrejo Timur",
                "Jl. Ahmad Yani Gadingrejo Timur",
                -5.3820,
                105.0510,
                "Pengelola SPPG Gadingrejo Timur",
                1400,
                "self_assessment",
                "self_assessment_submitted",
                None,
                None,
                None,
                None,
                None,
                None,
                SppgIndicators {
                    has_slhs: true,
                    slhs_expiry_date: "2028-03-01".to_owned(),
                    has_halal: false,
                    halal_expiry_date: String::new(),
                    head_present: true,
                    head_name: "Rudi Hartanto".to_owned(),
                    head_phone: "0822-8871-4430".to_owned(),
                    nutritionist_status: "ada_tekpang".to_owned(),
                    nutritionist_name: "Ayu Rahma, S.T.P.".to_owned(),
                    finance_present: true,
                    finance_name: "Sari".to_owned(),
                    chef_present: true,
                    chef_name: "Chef Wahyu".to_owned(),
                    chef_has_experience: true,
                    chef_paklaring_number: "PKL-GDR-2025".to_owned(),
                    drinking_water_source: "galon".to_owned(),
                    cooking_water_source: "pdam".to_owned(),
                    chiller_unit_count: 1,
                    chiller_temp_celsius: Some(4.5),
                    chiller_status: "optimal_le_5".to_owned(),
                    freezer_unit_count: 1,
                    freezer_temp_celsius: Some(-18.2),
                    freezer_status: "optimal_le_minus18".to_owned(),
                    stove_high_pressure_count: 2,
                    stove_low_pressure_count: 2,
                    stove_all_working: true,
                    sink_persiapan: true,
                    sink_pemorsian: true,
                    sink_pengolahan: true,
                    sink_kamar_mandi: true,
                    sink_jalan_masuk: true,
                    ipal_functioning: true,
                    grease_trap_functioning: true,
                    apar_available: true,
                    apar_is_valid: true,
                    apar_expiry_date: "2027-06-30".to_owned(),
                    label_has_time_limit: true,
                    label_has_no_takeaway: true,
                    land_area_sqm: 340.0,
                    building_area_sqm: 200.0,
                    area_compliance: "sesuai".to_owned(),
                    rack_dry_material: "stainless".to_owned(),
                    pallet_dry_material: "besi_plastik".to_owned(),
                    rack_wet_material: "besi_plastik".to_owned(),
                    pallet_wet_material: "besi_plastik".to_owned(),
                    production_flow_status: "sesuai_dengan_catatan".to_owned(),
                    production_flow_video_url: String::new(),
                    cctv_all_critical_points: true,
                    cctv_unit_count: 9,
                    internet_speed_test_available: true,
                    internet_download_mbps: 40.0,
                    evidence_photos: Default::default(),
                },
            ),
        ];

        for (
            insp_no,
            insp_date,
            code,
            name,
            stype,
            dist,
            vill,
            addr,
            lat,
            lng,
            insp,
            pm,
            mode,
            wf_status,
            kec_ver,
            kec_at,
            kec_notes,
            kab_ver,
            kab_at,
            kab_notes,
            ind,
        ) in seeds
        {
            let sc = calculate_bgn_scores(&ind, pm);
            let ind_json = serde_json::to_string(&ind).unwrap_or_else(|_| "{}".to_owned());
            create!(SppgAudit {
                inspection_number: Some(insp_no.to_owned()),
                inspection_date: insp_date,
                sppg_id_code: code,
                sppg_name: name,
                sppg_type: stype,
                district_name: dist,
                village_name: Some(vill.to_owned()),
                address: Some(addr.to_owned()),
                latitude: Some(lat),
                longitude: Some(lng),
                inspector_name: insp,
                beneficiary_count: pm,
                assessment_mode: mode,
                indicators_json: ind_json,
                score_legalitas_sdm: sc.score_legalitas_sdm,
                score_keamanan_pangan: sc.score_keamanan_pangan,
                score_lahan_keselamatan: sc.score_lahan_keselamatan,
                total_score: sc.total_score,
                grade: sc.grade,
                recommendation: sc.recommendation,
                recommendation_reason: kab_notes.map(str::to_owned),
                workflow_status: wf_status,
                kecamatan_verifier_name: kec_ver.map(str::to_owned),
                kecamatan_verified_at: kec_at.map(str::to_owned),
                kecamatan_notes: kec_notes.map(str::to_owned),
                kabupaten_verifier_name: kab_ver.map(str::to_owned),
                kabupaten_verified_at: kab_at.map(str::to_owned),
                kabupaten_notes: kab_notes.map(str::to_owned),
                satgas_leader_name: kab_ver.map(str::to_owned),
            })
            .await?;
        }

        Ok(())
    }
}
