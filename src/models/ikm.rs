use laravel::model::{create, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model(table = "ikm_responses")]
pub struct IkmResponse {
    pub id: Uuid,
    #[default]
    pub respondent_name: String,
    #[default]
    pub gender: String,
    #[default]
    pub age_group: String,
    #[default]
    pub education: String,
    #[default]
    pub occupation: String,
    #[default]
    pub service_type: String,
    #[default]
    pub u1_persyaratan: i32,
    #[default]
    pub u2_prosedur: i32,
    #[default]
    pub u3_waktu: i32,
    #[default]
    pub u4_biaya: i32,
    #[default]
    pub u5_produk: i32,
    #[default]
    pub u6_kompetensi: i32,
    #[default]
    pub u7_perilaku: i32,
    #[default]
    pub u8_pengaduan: i32,
    #[default]
    pub u9_sarana: i32,
    #[default]
    pub average_score: f64,
    #[default]
    pub ikm_score: f64,
    pub feedback: Option<String>,
    #[default]
    pub survey_year: i32,
    #[default]
    pub is_verified: bool,
    pub ip_address: Option<String>,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

impl IkmResponse {
    pub async fn seed_defaults_if_empty() -> laravel::Result<()> {
        let count = Self::query()
            .filter(Self::deleted_at.is_null())
            .count()
            .await?;

        if count > 0 {
            return Ok(());
        }

        // 10 sampel awal responden SKM BAPPERIDA Kabupaten Pringsewu (PermenPAN-RB No. 14/2017)
        let samples: [(&str, &str, &str, &str, &str, &str, [i32; 9], Option<&str>, i32); 10] = [
            (
                "Hendra Wijaya",
                "L",
                "31-40",
                "S1",
                "PNS/ASN",
                "Konsultasi Perencanaan (RKPD/RPJMD)",
                [4, 4, 3, 4, 4, 4, 4, 4, 3],
                Some("Koordinasi penyusunan Renja OPD berlangsung cepat dan petugas sangat informatif."),
                2026,
            ),
            (
                "Siti Rahmawati",
                "P",
                "20-30",
                "S1",
                "Pelajar/Mahasiswa",
                "Permohonan Data & Informasi",
                [4, 4, 4, 4, 4, 4, 4, 3, 4],
                Some("Permohonan data spasial dan dokumen RPJMD untuk penelitian skripsi dilayani gratis dan ramah."),
                2026,
            ),
            (
                "Ahmad Fauzi",
                "L",
                "41-50",
                "SMA/SMK",
                "Wiraswasta/UMKM",
                "Layanan Riset & Inovasi (RIDA)",
                [4, 3, 3, 4, 4, 4, 4, 4, 3],
                Some("Pendampingan pengajuan inovasi UMKM sangat membantu, mohon diperbanyak sosialisasi di pekon."),
                2026,
            ),
            (
                "Dewi Lestari",
                "P",
                "31-40",
                "S2/S3",
                "PNS/ASN",
                "Kunjungan / Koordinasi OPD",
                [4, 4, 4, 4, 4, 4, 4, 4, 4],
                Some("Pelayanan tim BAPPERIDA Pringsewu sangat profesional dan transparan."),
                2026,
            ),
            (
                "Budi Santoso",
                "L",
                "31-40",
                "D3",
                "Pegawai Swasta",
                "Permohonan Data & Informasi",
                [3, 4, 3, 4, 3, 4, 4, 3, 3],
                Some("Portal website baru jauh lebih mudah diakses lewat HP untuk mencari dokumen RKPD."),
                2026,
            ),
            (
                "Rina Kurniawati",
                "P",
                "20-30",
                "S1",
                "Masyarakat Umum",
                "Layanan Pengaduan / Aspirasi",
                [4, 3, 3, 4, 3, 4, 4, 4, 3],
                Some("Masukan musrenbang warga direspons dengan sopan dan jelas tindak lanjutnya."),
                2025,
            ),
            (
                "Eko Prasetyo",
                "L",
                "41-50",
                "S1",
                "PNS/ASN",
                "Konsultasi Perencanaan (RKPD/RPJMD)",
                [4, 4, 3, 4, 4, 4, 4, 3, 4],
                Some("Ruang konsultasi nyaman dan data capaian daerah mudah dipahami."),
                2025,
            ),
            (
                "Nadia Putri",
                "P",
                "20-30",
                "S1",
                "Pelajar/Mahasiswa",
                "Layanan Riset & Inovasi (RIDA)",
                [4, 4, 4, 4, 4, 4, 4, 4, 3],
                Some("Sangat apresiasi adanya fasilitas pengajuan lomba inovasi daerah secara online."),
                2026,
            ),
            (
                "Supriyanto",
                "L",
                ">50",
                "SMA/SMK",
                "Masyarakat Umum",
                "Permohonan Data & Informasi",
                [3, 3, 3, 4, 3, 3, 4, 3, 3],
                Some("Pelayanan tanpa pungutan biaya, petugas ramah dalam menjelaskan prosedur."),
                2025,
            ),
            (
                "Yuni Astuti",
                "P",
                "31-40",
                "S1",
                "Wiraswasta/UMKM",
                "Layanan Riset & Inovasi (RIDA)",
                [4, 4, 3, 4, 4, 4, 4, 4, 4],
                Some("Terus pertahankan kualitas pelayanan publik BAPPERIDA Kabupaten Pringsewu."),
                2026,
            ),
        ];

        for (name, gender, age, edu, occ, svc, scores, fb, yr) in samples {
            let sum: i32 = scores.iter().sum();
            let avg = f64::from(sum) / 9.0;
            let ikm = (avg * 25.0 * 100.0).round() / 100.0;

            create!(Self {
                respondent_name: name,
                gender,
                age_group: age,
                education: edu,
                occupation: occ,
                service_type: svc,
                u1_persyaratan: scores[0],
                u2_prosedur: scores[1],
                u3_waktu: scores[2],
                u4_biaya: scores[3],
                u5_produk: scores[4],
                u6_kompetensi: scores[5],
                u7_perilaku: scores[6],
                u8_pengaduan: scores[7],
                u9_sarana: scores[8],
                average_score: (avg * 100.0).round() / 100.0,
                ikm_score: ikm,
                feedback: fb.map(|s| s.to_owned()),
                survey_year: yr,
                is_verified: true,
            })
            .await?;
        }

        Ok(())
    }
}
