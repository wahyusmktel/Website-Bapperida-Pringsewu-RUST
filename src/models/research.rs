use laravel::model::{create, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model(table = "research_items")]
pub struct ResearchItem {
    pub id: Uuid,
    #[default]
    pub item_type: String,
    #[default]
    pub category: String,
    pub title: String,
    #[default]
    pub author_or_opd: String,
    #[default]
    pub year: i32,
    #[default]
    pub status_label: String,
    pub summary: String,
    pub image_path: Option<String>,
    pub pdf_path: Option<String>,
    #[default]
    pub download_count: i32,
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

#[model(table = "innovation_submissions")]
pub struct InnovationSubmission {
    pub id: Uuid,
    pub applicant_name: String,
    #[default]
    pub applicant_type: String,
    #[default]
    pub institution: String,
    pub email: String,
    pub phone: String,
    #[default]
    pub submission_type: String,
    pub title: String,
    #[default]
    pub sector: String,
    pub summary: String,
    pub proposal_pdf_path: Option<String>,
    #[default]
    pub status: String,
    pub admin_notes: Option<String>,
    pub ip_address: Option<String>,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

impl ResearchItem {
    pub async fn seed_defaults_if_empty() -> laravel::Result<()> {
        let count = Self::query()
            .filter(Self::deleted_at.is_null())
            .count()
            .await?;

        if count > 0 {
            return Ok(());
        }

        // Seed 10 item otentik RIDA Kabupaten Pringsewu mencakup 4 tipe (hasil_penelitian, layanan_inovasi, hibah_kompetisi, laporan_riset)
        let items: [(&str, &str, &str, &str, i32, &str, &str, Option<&str>, i32); 10] = [
            // HASIL PENELITIAN (3)
            (
                "hasil_penelitian",
                "Pertanian & Ketahanan Pangan",
                "Kajian Optimalisasi Irigasi Bendungan Way Sekampung terhadap Produktivitas Padi & Perikanan Air Tawar",
                "Bidang RIDA BAPPERIDA & Universitas Lampung",
                2025,
                "Terpublikasi",
                "Analisis dampak layanan irigasi teknis Bendungan Way Sekampung terhadap peningkatan indeks pertanaman (IP) padi di Gadingrejo–Pagelaran serta integrasi mina-padi budidaya perikanan air tawar.",
                Some("/images/hero/hero_way_sekampung.jpg"),
                1,
            ),
            (
                "hasil_penelitian",
                "UMKM & Ekonomi Kreatif",
                "Pemetaan Daya Saing Klaster UMKM Pangan Olahan dan Wastra Tapis Lampung Kabupaten Pringsewu",
                "Tim Kelitbangan BAPPERIDA Pringsewu",
                2024,
                "Terpublikasi",
                "Studi empiris terhadap 11.215+ pelaku UMKM lokal mengenai akses pembiayaan, sertifikasi halal/PIRT, kemasan modern, dan strategi ekspansi pemasaran digital lintas wilayah.",
                Some("/images/hero/hero_tugu_gajah.jpg"),
                2,
            ),
            (
                "hasil_penelitian",
                "Kesehatan & Pembangunan Manusia",
                "Evaluasi Efektivitas 8 Aksi Konvergensi Penurunan Stunting Berbasis Pangan Lokal di Pekon Lokus",
                "Bidang RIDA, Bidang PPM & Universitas Aisyah Pringsewu",
                2024,
                "Terpublikasi",
                "Riset evaluatif pelaksanaan PMT lokal berbahan ikan air tawar Pringsewu, peran Kader Pembangunan Manusia (KPM), dan cakupan sanitasi layak di pekon prioritas.",
                Some("/images/hero/hero_welcome_arch.jpg"),
                3,
            ),
            // LAYANAN INOVASI (3)
            (
                "layanan_inovasi",
                "Indeks Inovasi Daerah (IID / IGA)",
                "Klinik Pendampingan & Kurasi Inovasi Perangkat Daerah dan Pekon (IGA Kemendagri)",
                "Bidang RIDA BAPPERIDA Pringsewu",
                2025,
                "Layanan Aktif",
                "Pendampingan penyusunan proposal inovasi, pemenuhan 20 indikator kematangan inovasi daerah, video profil inovasi, hingga pelaporan resmi ke portal Indeks Inovasi Daerah Kemendagri.",
                None,
                4,
            ),
            (
                "layanan_inovasi",
                "Indeks Daya Saing Daerah (IDSD)",
                "Fasilitasi Pengukuran IDSD & Penguatan Ekosistem Riset Bersama BRIN",
                "Bidang RIDA & Walidata Satu Data",
                2025,
                "Layanan Aktif",
                "Koordinasi pemenuhan 4 aspek dan 12 pilar Indeks Daya Saing Daerah (IDSD) Badan Riset dan Inovasi Nasional (BRIN) serta penyusunan Peta Jalan Sistem Inovasi Daerah (SIDa).",
                None,
                5,
            ),
            (
                "layanan_inovasi",
                "Hak Kekayaan Intelektual (HKI)",
                "Fasilitasi Pendaftaran Merek, Hak Cipta & Paten Sederhana bagi Inovator Lokal",
                "BAPPERIDA & Dinas Koperindag Pringsewu",
                2025,
                "Layanan Aktif",
                "Layanan konsultasi dan fasilitasi pendaftaran HKI bagi pelaku UMKM, peneliti daerah, guru, pelajar, dan inventor masyarakat Kabupaten Pringsewu.",
                None,
                6,
            ),
            // HIBAH & KOMPETISI INOVASI (2)
            (
                "hibah_kompetisi",
                "Kompetisi Inovasi Daerah",
                "Pringsewu Innovation Award (PIA) — Lomba Inovasi Daerah Tingkat Kabupaten Pringsewu",
                "BAPPERIDA Kabupaten Pringsewu",
                2025,
                "Dibuka",
                "Ajang kompetisi tahunan inovasi bagi OPD, Kecamatan/Pekon, Pelajar/Mahasiswa, dan Masyarakat Umum untuk melahirkan solusi kreatif pelayanan publik, teknologi tepat guna, dan ekonomi lokal.",
                Some("/images/hero/hero_tugu_gajah.jpg"),
                7,
            ),
            (
                "hibah_kompetisi",
                "Hibah Riset Daerah",
                "Skema Kolaborasi Riset Terapan Pembangunan Daerah (BAPPERIDA × Perguruan Tinggi)",
                "Bidang RIDA BAPPERIDA Pringsewu",
                2025,
                "Berjalan",
                "Dukungan fasilitasi riset terapan bagi dosen, peneliti, dan mahasiswa yang mengangkat tema strategis RKPD Kabupaten Pringsewu: pangan, pariwisata, digitalisasi, dan lingkungan.",
                Some("/images/hero/hero_way_sekampung.jpg"),
                8,
            ),
            // LAPORAN RISET (2)
            (
                "laporan_riset",
                "Laporan Kelitbangan",
                "Laporan Profil Indeks Inovasi Daerah (IID) & Rekapitulasi Inovasi Kabupaten Pringsewu",
                "Bidang RIDA BAPPERIDA Pringsewu",
                2025,
                "Terpublikasi",
                "Dokumen resmi capaian kematangan inovasi perangkat daerah, inovasi pelayanan publik, serta rekomendasi peningkatan skor Innovative Government Award (IGA).",
                None,
                9,
            ),
            (
                "laporan_riset",
                "Dokumen IDSD",
                "Laporan Analisis Indeks Daya Saing Daerah (IDSD) Kabupaten Pringsewu",
                "Bidang RIDA BAPPERIDA Pringsewu",
                2024,
                "Terpublikasi",
                "Kajian komprehensif 12 pilar daya saing daerah mencakup institusi, infrastruktur, adopsi TIK, kesehatan, keterampilan, pasar produk, dan kapabilitas inovasi.",
                None,
                10,
            ),
        ];

        for (itype, cat, title, author, year, status, sum, img, ord) in items {
            create!(Self {
                item_type: itype,
                category: cat,
                title,
                author_or_opd: author,
                year,
                status_label: status,
                summary: sum,
                image_path: img.map(|s| s.to_owned()),
                pdf_path: None,
                download_count: 18 + ord * 4,
                sort_order: ord,
                is_active: true,
            })
            .await?;
        }

        Ok(())
    }
}
