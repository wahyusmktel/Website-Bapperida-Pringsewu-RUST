use laravel::model::{create, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model(table = "poverty_trends")]
pub struct PovertyTrend {
    pub id: Uuid,
    pub year: i32,
    #[default]
    pub poverty_rate: f64,
    #[default]
    pub poor_population_thousands: f64,
    #[default]
    pub poverty_line_idr: i32,
    #[default]
    pub depth_index_p1: f64,
    #[default]
    pub severity_index_p2: f64,
    #[default]
    pub target_rate: f64,
    pub notes: Option<String>,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

#[model(table = "poverty_programs")]
pub struct PovertyProgram {
    pub id: Uuid,
    #[default]
    pub pillar: String,
    pub title: String,
    #[default]
    pub accent_color: String,
    #[default]
    pub target_group: String,
    #[default]
    pub progress_percent: f64,
    #[default]
    pub lead_opd: String,
    pub summary: String,
    #[default]
    pub sort_order: i32,
    #[default]
    pub is_active: bool,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

impl PovertyTrend {
    pub async fn seed_defaults_if_empty() -> laravel::Result<()> {
        let count = Self::query()
            .filter(Self::deleted_at.is_null())
            .count()
            .await?;

        if count == 0 {
            // Data Kemiskinan Kabupaten Pringsewu berbasis rilis BPS (P0, Jiwa, Garis Kemiskinan, P1, P2)
            let trends: [(i32, f64, f64, i32, f64, f64, f64, &str); 5] = [
                (
                    2021,
                    9.85,
                    43.80,
                    472500,
                    1.12,
                    0.24,
                    9.90,
                    "Rilis BPS Kabupaten Pringsewu — Pemulihan ekonomi pasca pandemi",
                ),
                (
                    2022,
                    9.34,
                    42.75,
                    508200,
                    0.96,
                    0.21,
                    9.50,
                    "Rilis BPS 2022 — Turun 0,51 poin persentase dibanding 2021",
                ),
                (
                    2023,
                    9.14,
                    39.95,
                    546800,
                    0.82,
                    0.19,
                    9.10,
                    "Rilis BPS 2023 — Penguatan bansos & intervensi P3KE Desil 1",
                ),
                (
                    2024,
                    8.32,
                    34.42,
                    584400,
                    0.71,
                    0.16,
                    8.60,
                    "Rilis BPS 2024 — Penurunan signifikan 0,82% (P2 0,16 lebih baik dari rata-rata Provinsi 0,33)",
                ),
                (
                    2025,
                    7.95,
                    32.90,
                    612000,
                    0.65,
                    0.15,
                    8.20,
                    "Evaluasi TKPKD Kabupaten Pringsewu 2025 — Fokus penghapusan kemiskinan ekstrem",
                ),
            ];

            for (year, p0, pop, gk, p1, p2, tgt, note) in trends {
                create!(Self {
                    year,
                    poverty_rate: p0,
                    poor_population_thousands: pop,
                    poverty_line_idr: gk,
                    depth_index_p1: p1,
                    severity_index_p2: p2,
                    target_rate: tgt,
                    notes: Some(note.to_owned()),
                })
                .await?;
            }
        }

        PovertyProgram::seed_defaults_if_empty().await?;
        Ok(())
    }
}

impl PovertyProgram {
    pub async fn seed_defaults_if_empty() -> laravel::Result<()> {
        let count = Self::query()
            .filter(Self::deleted_at.is_null())
            .count()
            .await?;

        if count > 0 {
            return Ok(());
        }

        let programs: [(&str, &str, &str, &str, f64, &str, &str, i32); 8] = [
            (
                "perlindungan_sosial",
                "Bantuan Sosial PKH, BPNT & Layanan SLRT Bersahaja",
                "#b45309",
                "KPM Desil 1–2 (DTKS / P3KE)",
                94.0,
                "Dinas Sosial Kabupaten Pringsewu",
                "Penyaluran bantuan sosial reguler serta layanan terpadu satu pintu melalui Sekretariat Layanan Rujukan Terpadu (SLRT) Bersahaja untuk mempercepat akses warga rentan.",
                1,
            ),
            (
                "perlindungan_sosial",
                "Jaminan Kesehatan Daerah (UHC) & Beasiswa Pendidikan",
                "#b45309",
                "Keluarga Miskin & Siswa Rentan",
                96.5,
                "Dinas Kesehatan, Dinas Pendidikan",
                "Pembiayaan iuran JKN-PBI bagi penduduk tidak mampu serta bantuan perlengkapan & beasiswa pendidikan agar anak dari keluarga kurang mampu tidak putus sekolah.",
                2,
            ),
            (
                "pemberdayaan_ekonomi",
                "Pemberdayaan UMKM, Koperasi & Sertifikasi Produk",
                "#006c3a",
                "Pelaku Usaha Mikro & KPM Graduasi",
                88.5,
                "Dinas Koperindag, Dinas Pertanian",
                "Fasilitasi permodalan, bantuan sarana usaha produktif, sertifikasi halal/PIRT, dan pendampingan pemasaran digital bagi keluarga miskin produktif.",
                3,
            ),
            (
                "pemberdayaan_ekonomi",
                "Pelatihan Vokasi Kerja (BLK) & Padat Karya Tunai",
                "#006c3a",
                "Usia Produktif & Pengangguran Terbuka",
                86.0,
                "Dinas Tenaga Kerja, Dinas PMD",
                "Peningkatan keterampilan kerja bersertifikat dan program padat karya infrastruktur pekon untuk menaikkan pendapatan riil rumah tangga rentan.",
                4,
            ),
            (
                "infrastruktur_dasar",
                "Bedah Rumah Tidak Layak Huni (RTLH) & Sanitasi",
                "#0369a1",
                "Keluarga Miskin Ekstrem di 9 Kecamatan",
                91.0,
                "Dinas Perkim, Dinas PUPR",
                "Rehabilitasi rumah tidak layak huni, sambungan air minum bersih, dan pembangunan jamban sehat guna mengurangi kantong kemiskinan wilayah.",
                5,
            ),
            (
                "infrastruktur_dasar",
                "Akses Jalan Pekon, Irigasi & Listrik Rumah Tangga",
                "#0369a1",
                "Wilayah Kantong Kemiskinan",
                89.2,
                "Dinas PUPR, BAPPERIDA (Bidang IPW)",
                "Peningkatan konektivitas jalan penghubung sentra pertanian dan subsidi sambungan listrik rumah tangga miskin di wilayah penyangga selatan & utara.",
                6,
            ),
            (
                "kolaborasi_tkpkd",
                "Pemutakhiran Data Terpadu P3KE, DTKS & Regsosek",
                "#024425",
                "131 Pekon / Kelurahan",
                95.0,
                "BAPPERIDA, Dinas Sosial, BPS Pringsewu",
                "Verifikasi dan validasi berkala data sasaran by name by address agar seluruh bantuan lintas OPD, APBDes, dan CSR tepat sasaran tanpa tumpang tindih.",
                7,
            ),
            (
                "kolaborasi_tkpkd",
                "Sinergi Forum TJSLP/CSR, Baznas & Perguruan Tinggi",
                "#024425",
                "Multi-Pihak Daerah",
                87.5,
                "TKPKD, BAPPERIDA, Baznas Pringsewu",
                "Kolaborasi pembiayaan non-APBD bersama dunia usaha, Baznas, dan kampus untuk program bedah rumah, bantuan modal usaha, serta pendampingan keluarga rentan.",
                8,
            ),
        ];

        for (pillar, title, color, target, prog, opd, sum, ord) in programs {
            create!(Self {
                pillar,
                title,
                accent_color: color,
                target_group: target,
                progress_percent: prog,
                lead_opd: opd,
                summary: sum,
                sort_order: ord,
                is_active: true,
            })
            .await?;
        }

        Ok(())
    }
}
