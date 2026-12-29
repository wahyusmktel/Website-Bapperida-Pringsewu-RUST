use laravel::model::{create, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model(table = "musrenbang_proposals")]
pub struct MusrenbangProposal {
    pub id: Uuid,
    pub ticket_code: String,
    #[default]
    pub planning_year: i32,
    #[default]
    pub stage_level: String,
    pub district_name: String,
    #[default]
    pub village_name: String,
    #[default]
    pub sector: String,
    pub title: String,
    #[default]
    pub location_detail: String,
    #[default]
    pub volume_unit: String,
    #[default]
    pub estimated_budget: i64,
    pub description: String,
    pub proposer_name: String,
    #[default]
    pub proposer_role: String,
    #[default]
    pub proposer_phone: String,
    pub photo_path: Option<String>,
    pub proposal_pdf_path: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    #[default]
    pub target_opd: String,
    #[default]
    pub status: String,
    pub verifier_notes: Option<String>,
    pub ip_address: Option<String>,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

impl MusrenbangProposal {
    pub async fn seed_defaults_if_empty() -> laravel::Result<()> {
        let count = Self::query()
            .filter(Self::deleted_at.is_null())
            .count()
            .await?;

        if count > 0 {
            return Ok(());
        }

        // 8 sampel usulan E-Musrenbang RKPD 2027 lintas kecamatan Kabupaten Pringsewu
        let samples: [(&str, &str, &str, &str, &str, &str, &str, &str, i64, &str, &str, &str, &str, &str, Option<&str>); 8] = [
            (
                "MSRB-2027-00101",
                "kecamatan",
                "Gadingrejo",
                "Pekon Wonodadi",
                "Infrastruktur & Jalan",
                "Peningkatan Ruas Jalan Penghubung Sentra Padi Wonodadi – Tegalsari (Hotmix)",
                "Ruas Dusun II – Dusun IV Pekon Wonodadi",
                "1.200 Meter",
                1_450_000_000,
                "Memperlancar distribusi hasil panen padi dan akses anak sekolah antar pekon di lumbung pangan Gadingrejo.",
                "H. Sutrisno",
                "Delegasi Musrenbang Kecamatan",
                "Dinas PUPR Kabupaten Pringsewu",
                "diakomodir",
                Some("Disepakati pada Forum OPD & masuk prioritas RKPD 2027 Sub-kegiatan Rekonstruksi Jalan Kabupaten."),
            ),
            (
                "MSRB-2027-00102",
                "pekon",
                "Pagelaran",
                "Pekon Bumiratu",
                "Pertanian & Irigasi",
                "Rehabilitasi Saluran Irigasi Tersier Kawasan Penyangga Way Sekampung",
                "Hamparan Sawah Blok B & C Pekon Bumiratu",
                "850 Meter",
                680_000_000,
                "Mengoptimalkan pasokan air irigasi ke 145 Ha sawah produktif dan kolam budidaya ikan air tawar warga.",
                "Suherman",
                "Ketua Gapoktan Bumiratu",
                "Dinas PUPR & Dinas Pertanian",
                "diakomodir",
                Some("Selaras dengan Prioritas Daerah ketahanan pangan & kawasan strategis Way Sekampung."),
            ),
            (
                "MSRB-2027-00103",
                "kecamatan",
                "Pardasuka",
                "Pekon Pardasuka Timur",
                "Air Bersih & Sanitasi",
                "Pembangunan SPAM Perdesaan & Jaringan Pipa Air Bersih Layak",
                "Dusun III & Dusun IV Pardasuka Timur",
                "1 Paket (120 SR)",
                520_000_000,
                "Memenuhi kebutuhan air bersih layak rumah tangga di wilayah perbukitan sekaligus mendukung pencegahan stunting.",
                "M. Ridwan",
                "Kepala Pekon Pardasuka Timur",
                "Dinas PUPR & Dinas Kesehatan",
                "forum_opd",
                Some("Masuk daftar verifikasi teknis Forum OPD Bidang IPW untuk survei sumber mata air."),
            ),
            (
                "MSRB-2027-00104",
                "pekon",
                "Pringsewu",
                "Kelurahan Pringsewu Utara",
                "UMKM & Ekonomi",
                "Penataan Sentra Kuliner & Fasilitasi Kemasan Produk UMKM Lokal",
                "Koridor Pasar & Taman Kota Pringsewu Utara",
                "1 Paket (45 UMKM)",
                350_000_000,
                "Meningkatkan daya tarik sentra UMKM makanan olahan dan kerajinan Tapis Lampung agar naik kelas.",
                "Rini Wulandari",
                "Ketua Paguyuban UMKM",
                "Dinas Koperindag Kabupaten Pringsewu",
                "verifikasi_kecamatan",
                Some("Telah lolos skala prioritas Musrenbang Kecamatan Pringsewu."),
            ),
            (
                "MSRB-2027-00105",
                "pekon",
                "Adiluwih",
                "Pekon Enggalrejo",
                "Kesehatan & Stunting",
                "Pengadaan Alat Antropometri & Penguatan Posyandu Integrasi Layanan Primer (ILP)",
                "5 Posyandu Pekon Enggalrejo",
                "5 Paket",
                165_000_000,
                "Mendukung pengukuran akurat tumbuh kembang balita dan layanan ibu hamil pada pekon lokus prioritas stunting.",
                "Bidan Yulianti",
                "Kader Pembangunan Manusia (KPM)",
                "Dinas Kesehatan Kabupaten Pringsewu",
                "diakomodir",
                Some("Diprioritaskan dalam konvergensi 8 Aksi Penurunan Stunting RKPD 2027."),
            ),
            (
                "MSRB-2027-00106",
                "pekon",
                "Sukoharjo",
                "Pekon Sukoharjo III",
                "Pendidikan",
                "Rehabilitasi Ruang Kelas & Pembangunan Perpustakaan Digital SD Negeri",
                "SDN 2 Sukoharjo III",
                "3 Ruang Kelas",
                480_000_000,
                "Meningkatkan kenyamanan belajar siswa dan pemerataan mutu sarana pendidikan dasar SPM.",
                "Drs. Wahyudi",
                "Komite Sekolah / Delegasi Pekon",
                "Dinas Pendidikan & Kebudayaan",
                "forum_opd",
                Some("Sedang disinkronkan dengan data Dapodik & pagu DAK Fisik Pendidikan."),
            ),
            (
                "MSRB-2027-00107",
                "masyarakat",
                "Pagelaran Utara",
                "Pekon Fajar Mulia",
                "Infrastruktur & Jalan",
                "Pembangunan Jembatan Penghubung Dusun & Talud Penahan Longsor",
                "Perbatasan Dusun I – Dusun III Fajar Mulia",
                "1 Unit (12 Meter)",
                890_000_000,
                "Membuka isolasi akses angkut hasil kebun kakao dan kopi robusta masyarakat saat musim hujan.",
                "Hendra Saputra",
                "Tokoh Masyarakat Pekon",
                "Dinas PUPR & BPBD Pringsewu",
                "verifikasi_kecamatan",
                Some("Direkomendasikan Kecamatan Pagelaran Utara untuk survei lapangan Dinas PUPR."),
            ),
            (
                "MSRB-2027-00108",
                "masyarakat",
                "Ambarawa",
                "Pekon Ambarawa Barat",
                "Lingkungan & Kebencanaan",
                "Pembangunan TPS3R & Fasilitasi Bank Sampah Terpadu Pekon",
                "Lahan Kas Pekon Ambarawa Barat",
                "1 Unit TPS3R",
                420_000_000,
                "Mengurangi timbulan sampah rumah tangga serta mendorong ekonomi sirkular kompos bagi petani sekitar.",
                "Dian Permata",
                "Ketua Bank Sampah Pekon",
                "Dinas Lingkungan Hidup",
                "diajukan",
                None,
            ),
        ];

        for (code, stage, dist, vil, sec, title, loc, vol, budget, desc, pname, prole, opd, status, notes) in samples {
            create!(Self {
                ticket_code: code,
                planning_year: 2027,
                stage_level: stage,
                district_name: dist,
                village_name: vil,
                sector: sec,
                title,
                location_detail: loc,
                volume_unit: vol,
                estimated_budget: budget,
                description: desc,
                proposer_name: pname,
                proposer_role: prole,
                proposer_phone: "081272000000",
                photo_path: None,
                target_opd: opd,
                status,
                verifier_notes: notes.map(|s| s.to_owned()),
            })
            .await?;
        }

        Ok(())
    }
}
