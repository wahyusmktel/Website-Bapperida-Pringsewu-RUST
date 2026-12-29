use laravel::model::{create, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model(table = "development_achievements")]
pub struct DevelopmentAchievement {
    pub id: Uuid,
    pub section: String,
    pub code: String,
    pub title: String,
    pub value_display: String,
    #[default]
    pub numeric_value: f64,
    #[default]
    pub unit: String,
    pub delta_label: Option<String>,
    pub target_label: Option<String>,
    #[default]
    pub progress_percent: i32,
    #[default]
    pub status_tone: String,
    #[default]
    pub year: i32,
    pub notes: Option<String>,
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

#[model(table = "development_trends")]
pub struct DevelopmentTrend {
    pub id: Uuid,
    pub indicator_code: String,
    pub indicator_name: String,
    #[default]
    pub unit: String,
    pub year: i32,
    #[default]
    pub realization: f64,
    #[default]
    pub target: f64,
    #[default]
    pub sort_order: i32,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

impl DevelopmentAchievement {
    pub async fn seed_defaults_if_empty() -> laravel::Result<()> {
        let count = Self::query()
            .filter(Self::deleted_at.is_null())
            .count()
            .await?;

        if count == 0 {
            // 6 Indikator Makro + 12 Indikator Sektoral (4 klaster x 3 indikator)
            let items: [(&str, &str, &str, &str, f64, &str, &str, &str, i32, &str, i32, &str, i32); 18] = [
                // MAKRO (6 indikator utama)
                (
                    "makro",
                    "LPE",
                    "Pertumbuhan Ekonomi Daerah",
                    "4,37%",
                    4.37,
                    "%",
                    "+0,25% dari tahun sebelumnya",
                    "Target > 5,50%",
                    79,
                    "warning",
                    2025,
                    "Laju pertumbuhan PDRB atas dasar harga konstan Kabupaten Pringsewu.",
                    1,
                ),
                (
                    "makro",
                    "PDRB",
                    "PDRB per Kapita",
                    "Rp 34,27 Juta",
                    34.27,
                    "Rp Juta",
                    "Naik Rp 0,42 Juta (YoY)",
                    "Target Rp 38,20 Juta",
                    90,
                    "positive",
                    2025,
                    "Produk Domestik Regional Bruto per penduduk Kabupaten Pringsewu.",
                    2,
                ),
                (
                    "makro",
                    "TPT",
                    "Tingkat Pengangguran Terbuka (TPT)",
                    "3,89%",
                    3.89,
                    "%",
                    "Turun 0,58% (YoY)",
                    "Target < 3,50%",
                    86,
                    "warning",
                    2025,
                    "Persentase angkatan kerja yang belum terserap di pasar kerja.",
                    3,
                ),
                (
                    "makro",
                    "KEMISKINAN",
                    "Tingkat Kemiskinan",
                    "9,10%",
                    9.10,
                    "%",
                    "Turun 0,41% (YoY)",
                    "Target < 8,50%",
                    88,
                    "warning",
                    2025,
                    "Persentase penduduk berada di bawah garis kemiskinan daerah.",
                    4,
                ),
                (
                    "makro",
                    "IPM",
                    "Indeks Pembangunan Manusia (IPM)",
                    "72,29",
                    72.29,
                    "Poin",
                    "Naik 0,68 poin (Kategori Tinggi)",
                    "Target > 72,00",
                    96,
                    "positive",
                    2025,
                    "Capaian kualitas hidup masyarakat pada dimensi kesehatan, pendidikan, dan pengeluaran.",
                    5,
                ),
                (
                    "makro",
                    "GINI",
                    "Gini Ratio (Ketimpangan)",
                    "0,318",
                    0.318,
                    "Indeks",
                    "Membaik 0,010 (Ketimpangan Rendah)",
                    "Target < 0,323",
                    94,
                    "positive",
                    2025,
                    "Ukuran pemerataan distribusi pendapatan masyarakat Kabupaten Pringsewu.",
                    6,
                ),
                // INFRASTRUKTUR DAERAH (3 indikator)
                (
                    "infrastruktur",
                    "INFRA_JALAN",
                    "Jalan Mantap Kabupaten",
                    "82,4%",
                    82.4,
                    "%",
                    "Naik 1,8% dari tahun sebelumnya",
                    "Target 82,5%",
                    82,
                    "positive",
                    2025,
                    "Persentase panjang jalan kabupaten dalam kondisi baik dan sedang.",
                    1,
                ),
                (
                    "infrastruktur",
                    "INFRA_AIR",
                    "Akses Air Minum Layak",
                    "89,7%",
                    89.7,
                    "%",
                    "Melampaui target tahunan",
                    "Target 85,0%",
                    90,
                    "positive",
                    2025,
                    "Persentase rumah tangga dengan akses sumber air minum layak.",
                    2,
                ),
                (
                    "infrastruktur",
                    "INFRA_SANITASI",
                    "Akses Sanitasi Layak",
                    "81,4%",
                    81.4,
                    "%",
                    "Tercapai sesuai target RPJMD",
                    "Target 81,0%",
                    81,
                    "positive",
                    2025,
                    "Persentase rumah tangga dengan fasilitas sanitasi layak.",
                    3,
                ),
                // SOSIAL & SDM (3 indikator)
                (
                    "sosial",
                    "SOS_STUNTING",
                    "Prevalensi Stunting Balita",
                    "14,0%",
                    14.0,
                    "%",
                    "Turun 2,1% berkat aksi konvergensi",
                    "Target <= 14,0%",
                    86,
                    "positive",
                    2025,
                    "Hasil pemantauan status gizi balita terpadu di 9 kecamatan.",
                    1,
                ),
                (
                    "sosial",
                    "SOS_RLS",
                    "Rata-Rata Lama Sekolah (RLS)",
                    "8,12 Tahun",
                    8.12,
                    "Tahun",
                    "Naik 0,16 tahun",
                    "Target 8,50 Tahun",
                    82,
                    "positive",
                    2025,
                    "Rata-rata lama pendidikan formal penduduk usia 25 tahun ke atas.",
                    2,
                ),
                (
                    "sosial",
                    "SOS_AHH",
                    "Angka Harapan Hidup (AHH)",
                    "72,64 Tahun",
                    72.64,
                    "Tahun",
                    "Naik 0,23 tahun",
                    "Target 73,00 Tahun",
                    94,
                    "positive",
                    2025,
                    "Perkiraan rata-rata usia harapan hidup penduduk Kabupaten Pringsewu.",
                    3,
                ),
                // EKONOMI DAERAH (3 indikator)
                (
                    "ekonomi",
                    "EKO_UMKM",
                    "UMKM Aktif & Bertumbuh",
                    "11.215 Unit",
                    11215.0,
                    "Unit",
                    "Melampaui target 11.000 unit",
                    "Target 11.000 Unit",
                    95,
                    "positive",
                    2025,
                    "Jumlah pelaku usaha mikro, kecil, dan menengah aktif terdata.",
                    1,
                ),
                (
                    "ekonomi",
                    "EKO_TK",
                    "Serapan Tenaga Kerja Daerah",
                    "5.891 Orang",
                    5891.0,
                    "Orang",
                    "Sektor pertanian, UMKM & jasa",
                    "Target 6.200 Orang",
                    84,
                    "positive",
                    2025,
                    "Penyerapan tenaga kerja formal dan informal baru sepanjang tahun.",
                    2,
                ),
                (
                    "ekonomi",
                    "EKO_INVEST",
                    "Realisasi Investasi Daerah",
                    "Rp 785 Miliar",
                    785.0,
                    "Rp Miliar",
                    "Tumbuh 8,4% (YoY)",
                    "Target Rp 850 Miliar",
                    78,
                    "warning",
                    2025,
                    "Akumulasi realisasi penanaman modal PMDN & UMKM di Pringsewu.",
                    3,
                ),
                // LINGKUNGAN HIDUP (3 indikator)
                (
                    "lingkungan",
                    "LING_IKLH",
                    "Indeks Kualitas Lingkungan Hidup (IKLH)",
                    "81,83",
                    81.83,
                    "Poin",
                    "Kategori Baik",
                    "Target 82,00",
                    88,
                    "positive",
                    2025,
                    "Indeks komposit kualitas air, udara, dan tutupan lahan daerah.",
                    1,
                ),
                (
                    "lingkungan",
                    "LING_RTH",
                    "Cakupan Ruang Terbuka Hijau (RTH)",
                    "24,2%",
                    24.2,
                    "%",
                    "Melampaui target minimal 22%",
                    "Target 22,0%",
                    92,
                    "positive",
                    2025,
                    "Proporsi ruang terbuka hijau publik dan privat kawasan perkotaan.",
                    2,
                ),
                (
                    "lingkungan",
                    "LING_SAMPAH",
                    "Pengelolaan Sampah Terkelola",
                    "89,6%",
                    89.6,
                    "%",
                    "Peningkatan bank sampah pekon",
                    "Target 90,0%",
                    90,
                    "positive",
                    2025,
                    "Persentase timbulan sampah daerah yang tertangani dan terkurangi.",
                    3,
                ),
            ];

            for (
                section,
                code,
                title,
                value_display,
                numeric_value,
                unit,
                delta_label,
                target_label,
                progress_percent,
                status_tone,
                year,
                notes,
                sort_order,
            ) in items
            {
                create!(Self {
                    section,
                    code,
                    title,
                    value_display,
                    numeric_value,
                    unit,
                    delta_label: Some(delta_label.to_owned()),
                    target_label: Some(target_label.to_owned()),
                    progress_percent,
                    status_tone,
                    year,
                    notes: Some(notes.to_owned()),
                    sort_order,
                    is_active: true,
                })
                .await?;
            }
        }

        DevelopmentTrend::seed_defaults_if_empty().await?;
        Ok(())
    }
}

impl DevelopmentTrend {
    pub async fn seed_defaults_if_empty() -> laravel::Result<()> {
        let count = Self::query()
            .filter(Self::deleted_at.is_null())
            .count()
            .await?;

        if count > 0 {
            return Ok(());
        }

        // Data grafik tren multi-tahun (2020-2025) untuk 4 indikator makro interaktif
        let series: [(&str, &str, &str, i32, f64, f64, i32); 24] = [
            // LPE - Pertumbuhan Ekonomi (%)
            ("LPE", "Pertumbuhan Ekonomi Daerah", "%", 2020, 1.22, 3.50, 1),
            ("LPE", "Pertumbuhan Ekonomi Daerah", "%", 2021, 2.99, 3.50, 2),
            ("LPE", "Pertumbuhan Ekonomi Daerah", "%", 2022, 4.12, 4.00, 3),
            ("LPE", "Pertumbuhan Ekonomi Daerah", "%", 2023, 4.37, 4.50, 4),
            ("LPE", "Pertumbuhan Ekonomi Daerah", "%", 2024, 4.86, 5.00, 5),
            ("LPE", "Pertumbuhan Ekonomi Daerah", "%", 2025, 5.18, 5.50, 6),
            // IPM - Indeks Pembangunan Manusia (Poin)
            ("IPM", "Indeks Pembangunan Manusia (IPM)", "Poin", 2020, 70.11, 70.00, 1),
            ("IPM", "Indeks Pembangunan Manusia (IPM)", "Poin", 2021, 70.45, 70.40, 2),
            ("IPM", "Indeks Pembangunan Manusia (IPM)", "Poin", 2022, 70.69, 70.60, 3),
            ("IPM", "Indeks Pembangunan Manusia (IPM)", "Poin", 2023, 71.24, 71.10, 4),
            ("IPM", "Indeks Pembangunan Manusia (IPM)", "Poin", 2024, 71.61, 71.50, 5),
            ("IPM", "Indeks Pembangunan Manusia (IPM)", "Poin", 2025, 72.29, 72.00, 6),
            // KEMISKINAN - Tingkat Kemiskinan (%)
            ("KEMISKINAN", "Tingkat Kemiskinan Daerah", "%", 2020, 10.65, 10.50, 1),
            ("KEMISKINAN", "Tingkat Kemiskinan Daerah", "%", 2021, 10.31, 10.20, 2),
            ("KEMISKINAN", "Tingkat Kemiskinan Daerah", "%", 2022, 10.10, 10.00, 3),
            ("KEMISKINAN", "Tingkat Kemiskinan Daerah", "%", 2023, 9.76, 9.50, 4),
            ("KEMISKINAN", "Tingkat Kemiskinan Daerah", "%", 2024, 9.51, 9.20, 5),
            ("KEMISKINAN", "Tingkat Kemiskinan Daerah", "%", 2025, 9.10, 8.80, 6),
            // TPT - Tingkat Pengangguran Terbuka (%)
            ("TPT", "Tingkat Pengangguran Terbuka (TPT)", "%", 2020, 5.12, 4.80, 1),
            ("TPT", "Tingkat Pengangguran Terbuka (TPT)", "%", 2021, 4.85, 4.50, 2),
            ("TPT", "Tingkat Pengangguran Terbuka (TPT)", "%", 2022, 4.47, 4.20, 3),
            ("TPT", "Tingkat Pengangguran Terbuka (TPT)", "%", 2023, 4.18, 4.00, 4),
            ("TPT", "Tingkat Pengangguran Terbuka (TPT)", "%", 2024, 3.98, 3.80, 5),
            ("TPT", "Tingkat Pengangguran Terbuka (TPT)", "%", 2025, 3.89, 3.50, 6),
        ];

        for (code, name, unit, year, realization, target, sort_order) in series {
            create!(Self {
                indicator_code: code,
                indicator_name: name,
                unit,
                year,
                realization,
                target,
                sort_order,
            })
            .await?;
        }

        Ok(())
    }
}
