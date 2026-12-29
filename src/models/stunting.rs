use laravel::model::{create, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model(table = "stunting_trends")]
pub struct StuntingTrend {
    pub id: Uuid,
    pub year: i32,
    #[default]
    pub ssgi_rate: f64,
    #[default]
    pub eppgbm_rate: f64,
    #[default]
    pub target_rate: f64,
    #[default]
    pub lokus_villages_count: i32,
    pub notes: Option<String>,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

#[model(table = "stunting_actions")]
pub struct StuntingAction {
    pub id: Uuid,
    #[default]
    pub category: String,
    #[default]
    pub step_number: i32,
    pub title: String,
    pub district_name: Option<String>,
    pub target_label: Option<String>,
    #[default]
    pub progress_percent: f64,
    #[default]
    pub lead_opd: String,
    pub description: String,
    #[default]
    pub is_active: bool,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

impl StuntingTrend {
    pub async fn seed_defaults_if_empty() -> laravel::Result<()> {
        let count = Self::query()
            .filter(Self::deleted_at.is_null())
            .count()
            .await?;

        if count == 0 {
            // Tren Prevalensi Stunting Kabupaten Pringsewu (SSGI/SKI & e-PPGBM)
            let trends: [(i32, f64, f64, f64, i32, &str); 5] = [
                (2021, 19.0, 6.8, 18.0, 10, "Survei Status Gizi Indonesia (SSGI 2021)"),
                (2022, 16.2, 5.9, 16.0, 12, "Survei Status Gizi Indonesia (SSGI 2022) — Turun 2,8%"),
                (2023, 14.1, 5.1, 14.5, 15, "Survei Kesehatan Indonesia (SKI 2023) — Mendekati Target Nasional"),
                (2024, 12.8, 4.6, 14.0, 15, "Evaluasi TPPS & Pengukuran Serentak e-PPGBM 2024"),
                (2025, 11.5, 4.2, 13.0, 12, "Capaian Konvergensi TPPS Kabupaten Pringsewu 2025"),
            ];

            for (year, ssgi, eppgbm, target, lokus, note) in trends {
                create!(Self {
                    year,
                    ssgi_rate: ssgi,
                    eppgbm_rate: eppgbm,
                    target_rate: target,
                    lokus_villages_count: lokus,
                    notes: Some(note.to_owned()),
                })
                .await?;
            }
        }

        StuntingAction::seed_defaults_if_empty().await?;
        Ok(())
    }
}

impl StuntingAction {
    pub async fn seed_defaults_if_empty() -> laravel::Result<()> {
        let count = Self::query()
            .filter(Self::deleted_at.is_null())
            .count()
            .await?;

        if count > 0 {
            return Ok(());
        }

        // 8 Aksi Konvergensi + Intervensi Gizi Spesifik + Intervensi Gizi Sensitif + Lokus Pekon Prioritas
        let items: [(&str, i32, &str, Option<&str>, &str, f64, &str, &str); 18] = [
            // 8 AKSI KONVERGENSI
            (
                "aksi_konvergensi",
                1,
                "Analisis Situasi Program Penurunan Stunting",
                None,
                "100% Terlaksana",
                100.0,
                "BAPPERIDA (Bidang PPM), Dinas Kesehatan",
                "Pemetaan sebaran prevalensi stunting antar-kecamatan & pekon, analisis kesenjangan layanan 1000 HPK, serta penentuan pekon lokus prioritas tahun berjalan.",
            ),
            (
                "aksi_konvergensi",
                2,
                "Penyusunan Rencana Kegiatan Konvergensi",
                None,
                "Terintegrasi RKPD",
                96.0,
                "BAPPERIDA, Seluruh OPD TPPS",
                "Integrasi program dan penganggaran intervensi spesifik & sensitif lintas OPD serta alokasi Dana Desa/Pekon dalam RKPD dan APBD Kabupaten Pringsewu.",
            ),
            (
                "aksi_konvergensi",
                3,
                "Pelaksanaan Rembuk Stunting Kabupaten & Pekon",
                None,
                "131 Pekon/Kel",
                100.0,
                "BAPPERIDA, Dinas PMD, TPPS Kabupaten",
                "Forum komitmen bersama Bupati, DPRD, OPD, Camat, Kepala Pekon, TP-PKK, akademisi, dan CSR untuk menyepakati aksi konvergensi penurunan stunting.",
            ),
            (
                "aksi_konvergensi",
                4,
                "Peraturan Bupati tentang Peran Pekon dalam Penurunan Stunting",
                None,
                "Perbup Berlaku",
                100.0,
                "Bagian Hukum Setda, Dinas PMD, BAPPERIDA",
                "Kepastian payung hukum kewenangan pekon dalam penganggaran PMT lokal, insentif Kader Pembangunan Manusia (KPM), dan layanan Posyandu ILP.",
            ),
            (
                "aksi_konvergensi",
                5,
                "Pembinaan Kader Pembangunan Manusia (KPM) & TPK",
                None,
                "100% Pekon Aktif",
                94.0,
                "Dinas PMD, Dinas P3AP2KB",
                "Peningkatan kapasitas KPM, Tim Pendamping Keluarga (TPK), dan kader Posyandu untuk pendampingan calon pengantin, ibu hamil, dan balita berisiko stunting.",
            ),
            (
                "aksi_konvergensi",
                6,
                "Sistem Manajemen Data Stunting Terpadu (e-PPGBM)",
                None,
                "By Name By Address",
                92.0,
                "Dinas Kesehatan, Diskominfo, BAPPERIDA",
                "Pemutakhiran rutin data antropometri balita di aplikasi e-PPGBM serta sinkronisasi data Keluarga Risiko Stunting (KRS) lintas kecamatan.",
            ),
            (
                "aksi_konvergensi",
                7,
                "Pengukuran & Publikasi Data Stunting Berkala",
                None,
                "Publikasi Tahunan",
                95.0,
                "Dinas Kesehatan, BAPPERIDA",
                "Gerakan pengukuran dan penimbangan balita serentak di seluruh Posyandu menggunakan alat antropometri terstandar serta publikasi terbuka ke masyarakat.",
            ),
            (
                "aksi_konvergensi",
                8,
                "Reviu Kinerja Tahunan Konvergensi Stunting",
                None,
                "Evaluasi TPPS",
                90.0,
                "BAPPERIDA, Inspektorat, TPPS Kabupaten",
                "Evaluasi efektivitas realisasi anggaran dan capaian indikator 8 aksi konvergensi sebagai dasar perbaikan perencanaan lokus tahun berikutnya.",
            ),
            // INTERVENSI GIZI SPESIFIK (1000 HPK)
            (
                "gizi_spesifik",
                1,
                "Suplementasi Tablet Tambah Darah (TTD) Remaja Putri & Ibu Hamil",
                None,
                "Cakupan >= 90%",
                88.5,
                "Dinas Kesehatan, Puskesmas",
                "Pemberian TTD rutin bagi remaja putri di sekolah (SMP/SMA) dan minimal 90 tablet bagi ibu hamil untuk mencegah anemia dan bayi berat lahir rendah (BBLR).",
            ),
            (
                "gizi_spesifik",
                2,
                "Pemberian Makanan Tambahan (PMT) Berbahan Pangan Lokal",
                None,
                "Balita Gizi Kurang & Bumil KEK",
                91.0,
                "Dinas Kesehatan, TP-PKK, Pemerintah Pekon",
                "Intervensi PMT kaya protein hewani (ikan air tawar Pringsewu, telur, unggas) bagi balita bermasalah gizi dan ibu hamil Kurang Energi Kronis (KEK).",
            ),
            (
                "gizi_spesifik",
                3,
                "Promosi ASI Eksklusif, MP-ASI Kaya Protein & Imunisasi Lengkap",
                None,
                "1000 HPK Prioritas",
                86.0,
                "Dinas Kesehatan, Bidan Desa, Kader Posyandu",
                "Edukasi konseling menyusui, praktik pemberian MP-ASI bergizi seimbang sejak usia 6 bulan, serta pemenuhan imunisasi dasar lengkap di Posyandu.",
            ),
            // INTERVENSI GIZI SENSITIF
            (
                "gizi_sensitif",
                1,
                "Akses Air Minum Layak & Sanitasi Aman (ODF / STBM)",
                None,
                "Akses Layak >= 92%",
                89.2,
                "Dinas PUPR, Dinas Perkim, Dinas Kesehatan",
                "Pembangunan sarana SPAM perdesaan, jamban keluarga sehat, serta pendampingan Sanitasi Total Berbasis Masyarakat (STBM) untuk memutus penyakit infeksi balita.",
            ),
            (
                "gizi_sensitif",
                2,
                "Pendampingan Calon Pengantin (Elsimil) & Keluarga Risiko Stunting",
                None,
                "TPK 9 Kecamatan",
                93.0,
                "Dinas P3AP2KB, Kemenag Pringsewu",
                "Skrining kesehatan pra-nikah minimal 3 bulan sebelum menikah melalui aplikasi Elsimil serta pendampingan berkala bagi keluarga berisiko stunting.",
            ),
            (
                "gizi_sensitif",
                3,
                "Jaminan Kesehatan (UHC) & Bantuan Pangan Keluarga Rentan",
                None,
                "KPM DTKS / KRS",
                94.5,
                "Dinas Sosial, Dinas Ketahanan Pangan",
                "Integrasi kepesertaan JKN bagi keluarga miskin dan penyaluran bantuan pangan bergizi serta program Pekarangan Pangan Lestari (P2L) di pekon lokus.",
            ),
            // LOKUS PEKON PRIORITAS
            (
                "lokus_pekon",
                1,
                "Pekon Wonodadi — Lokus Konvergensi Terpadu",
                Some("Gadingrejo"),
                "Lokus Prioritas",
                88.0,
                "Kecamatan Gadingrejo, Puskesmas Gadingrejo",
                "Penguatan Posyandu ILP, dapur sehat atasi stunting (Dashat), dan perbaikan sanitasi lingkungan pekon.",
            ),
            (
                "lokus_pekon",
                2,
                "Pekon Yogyakarta Selatan — Intervensi Gizi & Sanitasi",
                Some("Gadingrejo"),
                "Lokus Prioritas",
                85.0,
                "Kecamatan Gadingrejo, TP-PKK Pekon",
                "Pendampingan balita berisiko stunting berbasis pangan lokal ikan air tawar serta edukasi pola asuh 1000 HPK.",
            ),
            (
                "lokus_pekon",
                3,
                "Pekon Enggalrejo — Fokus Konvergensi Hulu",
                Some("Adiluwih"),
                "Lokus Prioritas",
                82.0,
                "Kecamatan Adiluwih, Puskesmas Adiluwih",
                "Perluasan akses air bersih layak, pemantauan antropometri berkala, dan pemberdayaan KPM pekon.",
            ),
            (
                "lokus_pekon",
                4,
                "Pekon Fajar Mulia & Wilayah Penyangga Pagelaran Utara",
                Some("Pagelaran Utara"),
                "Fokus Konvergensi",
                79.0,
                "Kecamatan Pagelaran Utara, TPPS Kabupaten",
                "Intervensi jemput bola tenaga kesehatan, distribusi PMT lokal, dan kolaborasi Forum TJSLP/CSR untuk perbaikan rumah & sanitasi.",
            ),
        ];

        for (cat, step, title, dist, target_lbl, prog, opd, desc) in items {
            create!(Self {
                category: cat,
                step_number: step,
                title,
                district_name: dist.map(|d| d.to_owned()),
                target_label: Some(target_lbl.to_owned()),
                progress_percent: prog,
                lead_opd: opd,
                description: desc,
                is_active: true,
            })
            .await?;
        }

        Ok(())
    }
}
