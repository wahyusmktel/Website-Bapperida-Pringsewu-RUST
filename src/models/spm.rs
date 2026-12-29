use laravel::model::{create, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model(table = "spm_sectors")]
pub struct SpmSector {
    pub id: Uuid,
    #[default]
    pub sector_code: String,
    pub title: String,
    #[default]
    pub accent_color: String,
    #[default]
    pub achieved_percent: f64,
    #[default]
    pub target_percent: f64,
    #[default]
    pub mutu_percent: f64,
    #[default]
    pub penerima_percent: f64,
    #[default]
    pub data_year: i32,
    #[default]
    pub lead_opd: String,
    pub summary: String,
    pub service_types: Option<String>,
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

#[model(table = "spm_trends")]
pub struct SpmTrend {
    pub id: Uuid,
    pub year: i32,
    #[default]
    pub average_index: f64,
    #[default]
    pub target_index: f64,
    #[default]
    pub category_label: String,
    pub notes: Option<String>,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

impl SpmSector {
    pub async fn seed_defaults_if_empty() -> laravel::Result<()> {
        let count = Self::query()
            .filter(Self::deleted_at.is_null())
            .count()
            .await?;

        if count == 0 {
            // 6 Bidang Urusan Wajib Pelayanan Dasar sesuai PP No. 2/2018 & Permendagri No. 59/2021
            let sectors: [(&str, &str, &str, f64, f64, f64, f64, &str, &str, &str, i32); 6] = [
                (
                    "pendidikan",
                    "Bidang Pendidikan",
                    "#024425",
                    96.4,
                    100.0,
                    95.8,
                    97.0,
                    "Dinas Pendidikan dan Kebudayaan Kabupaten Pringsewu",
                    "Pemenuhan hak layanan pendidikan dasar bagi warga negara usia 5–18 tahun melalui PAUD, SD, SMP, serta pendidikan kesetaraan di seluruh 9 kecamatan.",
                    "Pelayanan Pendidikan Anak Usia Dini (PAUD usia 5–6 tahun); Pelayanan Pendidikan Dasar (SD & SMP usia 7–15 tahun); Pelayanan Pendidikan Kesetaraan (usia 7–18 tahun belum menyelesaikan pendidikan dasar).",
                    1,
                ),
                (
                    "kesehatan",
                    "Bidang Kesehatan",
                    "#006c3a",
                    95.2,
                    100.0,
                    94.6,
                    95.8,
                    "Dinas Kesehatan & RSUD Kabupaten Pringsewu",
                    "Jaminan 12 jenis pelayanan kesehatan dasar bagi ibu hamil, bayi, balita, usia pendidikan dasar, usia produktif, lansia, serta penanganan penyakit menular & tidak menular.",
                    "Pelayanan kesehatan ibu hamil & ibu bersalin; Pelayanan kesehatan bayi baru lahir & balita; Pelayanan kesehatan usia pendidikan dasar, usia produktif & lansia; Pelayanan penderita hipertensi, diabetes melitus, ODGJ berat, TB & risiko HIV.",
                    2,
                ),
                (
                    "pu",
                    "Bidang Pekerjaan Umum",
                    "#0369a1",
                    93.8,
                    98.0,
                    93.0,
                    94.5,
                    "Dinas Pekerjaan Umum dan Penataan Ruang (PUPR)",
                    "Pemenuhan kebutuhan pokok air minum sehari-hari dan pengolahan air limbah domestik yang aman bagi rumah tangga Kabupaten Pringsewu.",
                    "Pemenuhan kebutuhan pokok air minum sehari-hari (SPAM jaringan perpipaan & non-perpipaan); Penyediaan pelayanan pengolahan air limbah domestik (SPALD-S & SPALD-T).",
                    3,
                ),
                (
                    "perumahan",
                    "Bidang Perumahan Rakyat",
                    "#b45309",
                    92.1,
                    96.0,
                    91.5,
                    92.8,
                    "Dinas Perumahan, Kawasan Permukiman & Pertanahan",
                    "Penyediaan dan rehabilitasi rumah layak huni bagi masyarakat terdampak bencana serta fasilitasi relokasi program pemerintah daerah.",
                    "Penyediaan dan rehabilitasi rumah yang layak huni bagi korban bencana kabupaten; Fasilitasi penyediaan rumah yang layak huni bagi masyarakat terkena relokasi program Pemda.",
                    4,
                ),
                (
                    "trantibumlinmas",
                    "Bidang Trantibumlinmas",
                    "#1e3a8a",
                    91.5,
                    96.0,
                    90.8,
                    92.2,
                    "Satuan Polisi Pamong Praja, BPBD & Damkar",
                    "Pelayanan ketenteraman dan ketertiban umum, pencegahan & kesiapsiagaan bencana, serta penyelamatan dan evakuasi korban kebakaran.",
                    "Pelayanan ketenteraman dan ketertiban umum (penegakan Perda/Perkada); Pelayanan informasi rawan bencana, pencegahan & penyelamatan korban bencana; Pelayanan penyelamatan dan evakuasi korban kebakaran.",
                    5,
                ),
                (
                    "sosial",
                    "Bidang Sosial",
                    "#0f766e",
                    90.4,
                    95.0,
                    89.8,
                    91.0,
                    "Dinas Sosial Kabupaten Pringsewu",
                    "Rehabilitasi sosial dasar di luar panti bagi penyandang disabilitas, anak terlantar, lansia terlantar, serta perlindungan dan jaminan sosial korban bencana.",
                    "Rehabilitasi sosial dasar penyandang disabilitas terlantar di luar panti; Rehabilitasi sosial dasar anak terlantar & lansia terlantar di luar panti; Rehabilitasi sosial tuna sosial/gelandangan; Perlindungan & jaminan sosial saat dan setelah tanggap darurat bencana.",
                    6,
                ),
            ];

            for (code, title, color, ach, tgt, mutu, pen, opd, sum, svc, ord) in sectors {
                create!(Self {
                    sector_code: code,
                    title,
                    accent_color: color,
                    achieved_percent: ach,
                    target_percent: tgt,
                    mutu_percent: mutu,
                    penerima_percent: pen,
                    data_year: 2025,
                    lead_opd: opd,
                    summary: sum,
                    service_types: Some(svc.to_owned()),
                    sort_order: ord,
                    is_active: true,
                })
                .await?;
            }
        }

        SpmTrend::seed_defaults_if_empty().await?;
        SpmMedia::seed_defaults_if_empty().await?;
        Ok(())
    }
}

#[model(table = "spm_media")]
pub struct SpmMedia {
    pub id: Uuid,
    #[default]
    pub media_type: String,
    #[default]
    pub sector_code: String,
    pub title: String,
    pub caption: Option<String>,
    pub youtube_url: Option<String>,
    pub image_path: Option<String>,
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

impl SpmMedia {
    pub async fn seed_defaults_if_empty() -> laravel::Result<()> {
        let count = Self::query()
            .filter(Self::deleted_at.is_null())
            .count()
            .await?;

        if count > 0 {
            return Ok(());
        }

        let items: [(&str, &str, &str, &str, Option<&str>, Option<&str>, i32); 6] = [
            (
                "video",
                "umum",
                "Rapat Koordinasi & Evaluasi Penerapan SPM Kabupaten Pringsewu",
                "Sinergi 6 Perangkat Daerah pengampu pelayanan dasar dalam pelaporan e-SPM Kemendagri.",
                Some("https://www.youtube.com/watch?v=aqz-KE-bpKQ"),
                None,
                1,
            ),
            (
                "video",
                "kesehatan",
                "Sosialisasi Standar Pelayanan Dasar Kesehatan & Pendidikan Pringsewu",
                "Dokumentasi pemenuhan mutu layanan dasar pada Puskesmas dan satuan pendidikan daerah.",
                Some("https://www.youtube.com/watch?v=ScMzIvxBSi4"),
                None,
                2,
            ),
            (
                "photo",
                "pu",
                "Infrastruktur Air Bersih & Sumber Daya Air Way Sekampung",
                "Dukungan pemenuhan SPM Bidang Pekerjaan Umum untuk kebutuhan pokok air minum masyarakat.",
                None,
                Some("/images/hero/hero_way_sekampung.jpg"),
                1,
            ),
            (
                "photo",
                "umum",
                "Koordinasi Tim Penerapan SPM di Komplek Pemda Pringsewu",
                "Pengawalan integrasi target SPM 6 bidang urusan wajib ke dalam dokumen RKPD daerah.",
                None,
                Some("/images/hero/hero_welcome_arch.jpg"),
                2,
            ),
            (
                "photo",
                "trantibumlinmas",
                "Penataan Kawasan Publik & Layanan Ketertiban Umum Pringsewu",
                "Komitmen layanan Trantibumlinmas dan kesiapsiagaan bencana di pusat kota Kabupaten Pringsewu.",
                None,
                Some("/images/hero/hero_tugu_gajah.jpg"),
                3,
            ),
            (
                "photo",
                "pendidikan",
                "Monitoring Sarana Layanan Pendidikan & Sosial Masyarakat",
                "Pemantauan lapangan pemenuhan standar mutu dan penerima layanan dasar di tingkat kecamatan.",
                None,
                Some("https://images.unsplash.com/photo-1524178232363-1fb2b075b655?auto=format&fit=crop&w=1000&q=80"),
                4,
            ),
        ];

        for (mtype, scode, title, cap, yt, img, ord) in items {
            create!(Self {
                media_type: mtype,
                sector_code: scode,
                title,
                caption: Some(cap.to_owned()),
                youtube_url: yt.map(|s| s.to_owned()),
                image_path: img.map(|s| s.to_owned()),
                sort_order: ord,
                is_active: true,
            })
            .await?;
        }

        Ok(())
    }
}

impl SpmTrend {
    pub async fn seed_defaults_if_empty() -> laravel::Result<()> {
        let count = Self::query()
            .filter(Self::deleted_at.is_null())
            .count()
            .await?;

        if count > 0 {
            return Ok(());
        }

        let trends: [(i32, f64, f64, &str, &str); 5] = [
            (2021, 84.6, 88.0, "Tuntas Muda", "Penerapan awal pemetaan 6 bidang SPM sesuai PP No. 2/2018"),
            (2022, 88.4, 90.0, "Tuntas Madya", "Penyelarasan pelaporan e-SPM Kemendagri & Permendagri 59/2021"),
            (2023, 91.6, 92.0, "Tuntas Utama", "Peningkatan signifikan capaian Pendidikan, Kesehatan & PU"),
            (2024, 92.8, 94.0, "Tuntas Utama", "Integrasi target SPM ke dalam RKPD & Renja 6 OPD pengampu"),
            (2025, 93.2, 95.0, "Tuntas Utama", "Capaian rata-rata 6 bidang pelayanan dasar Kabupaten Pringsewu"),
        ];

        for (year, avg, tgt, cat, note) in trends {
            create!(Self {
                year,
                average_index: avg,
                target_index: tgt,
                category_label: cat,
                notes: Some(note.to_owned()),
            })
            .await?;
        }

        Ok(())
    }
}
