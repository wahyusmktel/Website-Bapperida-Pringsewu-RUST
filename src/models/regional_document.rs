use laravel::model::{create, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model]
pub struct RegionalDocument {
    pub id: Uuid,
    pub category_slug: String,
    pub doc_type: String,
    pub title: String,
    pub slug: String,
    pub year: i32,
    pub document_number: String,
    pub description: String,
    pub file_path: Option<String>,
    pub file_size_label: String,
    #[default]
    pub downloads_count: i32,
    #[default]
    pub is_published: bool,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

impl RegionalDocument {
    pub async fn seed_defaults_if_empty() -> laravel::Result<()> {
        let count = Self::query()
            .filter(Self::deleted_at.is_null())
            .count()
            .await?;
        if count > 0 {
            return Ok(());
        }

        let defaults: &[(&str, &str, &str, &str, i32, &str, &str, &str, i32)] = &[
            (
                "perencanaan",
                "RKPD",
                "Rencana Kerja Pemerintah Daerah (RKPD) Kabupaten Pringsewu Tahun 2026",
                "rkpd-kabupaten-pringsewu-2026",
                2026,
                "Perbup No. 18 Tahun 2025",
                "Dokumen RKPD memuat rancangan kerangka ekonomi daerah, prioritas pembangunan daerah, serta rencana kerja dan pendanaan untuk tahun 2026.",
                "14.2 MB",
                184,
            ),
            (
                "perencanaan",
                "Renja",
                "Rencana Kerja (Renja) BAPPERIDA Kabupaten Pringsewu Tahun 2026",
                "renja-bapperida-kabupaten-pringsewu-2026",
                2026,
                "Renja-BAPPERIDA-2026",
                "Matriks target program kerja teknis operasional 5 bidang perencana dan kesekretariatan BAPPERIDA Kabupaten Pringsewu tahun anggaran 2026.",
                "6.7 MB",
                140,
            ),
            (
                "perencanaan",
                "RPJMD",
                "Rencana Pembangunan Jangka Menengah Daerah (RPJMD) Kabupaten Pringsewu 2025–2029",
                "rpjmd-kabupaten-pringsewu-2025-2029",
                2025,
                "Perda No. 04 Tahun 2025",
                "Arah kebijakan dan strategi pembangunan lima tahunan Kabupaten Pringsewu menuju daerah yang Mandiri, Aman, Kondusif, Maju, Unggul, dan Religius.",
                "28.4 MB",
                420,
            ),
            (
                "perencanaan",
                "RPJPD",
                "Rencana Pembangunan Jangka Panjang Daerah (RPJPD) Kabupaten Pringsewu 2025–2045",
                "rpjpd-kabupaten-pringsewu-2025-2045",
                2025,
                "Perda No. 01 Tahun 2025",
                "Visi haluan besar pembangunan Pringsewu 20 tahun ke depan menuju Kabupaten Berdaya Saing, Harmonis, dan Berkelanjutan.",
                "32.5 MB",
                310,
            ),
            (
                "perencanaan",
                "Renstra",
                "Rencana Strategis (Renstra) BAPPERIDA Kabupaten Pringsewu Tahun 2025–2029",
                "renstra-bapperida-kabupaten-pringsewu-2025-2029",
                2025,
                "Kepka Bapperida No. 02/2025",
                "Renstra BAPPERIDA memuat visi teknis perencanaan, target indeks inovasi daerah, penguatan riset kebijakan, dan roadmap pelayanan publik.",
                "8.6 MB",
                95,
            ),
            (
                "perencanaan",
                "P-RKPD",
                "Perubahan Rencana Kerja Pemerintah Daerah (P-RKPD) Kabupaten Pringsewu Tahun 2025",
                "p-rkpd-kabupaten-pringsewu-2025",
                2025,
                "Perbup No. 24 Tahun 2025",
                "Penyesuaian target indikator kinerja makro, realokasi belanja prioritas daerah, dan evaluasi capaian semester I tahun 2025.",
                "16.8 MB",
                195,
            ),
            (
                "kajian",
                "Kajian",
                "Kajian Strategis Penanganan Kemiskinan Ekstrem dan Stunting Berbasis Spasial",
                "kajian-penanganan-kemiskinan-ekstrem-stunting-2025",
                2025,
                "Naskah Akademik 08/RIDA/2025",
                "Kajian kolaboratif BAPPERIDA bersama akademisi untuk pemetaan intervensi gizi terpadu dan penurunan kemiskinan di 9 kecamatan.",
                "5.2 MB",
                112,
            ),
            (
                "kajian",
                "Kajian",
                "Kajian Kelayakan Pengembangan Kawasan Sentra Agribisnis Terpadu Pringsewu",
                "kajian-kawasan-sentra-agribisnis-terpadu-2025",
                2025,
                "Kajian Teknis 12/PSDA/2025",
                "Studi kelayakan rantai pasok hilirisasi komoditas beras, hortikultura, dan perkebunan terintegrasi di Kabupaten Pringsewu.",
                "7.4 MB",
                88,
            ),
            (
                "analisis",
                "Analisis",
                "Analisis Ekonomi Makro dan Proyeksi Pertumbuhan PDRB Kabupaten Pringsewu 2025–2029",
                "analisis-ekonomi-makro-pdrb-pringsewu-2025-2029",
                2025,
                "Analisis-Makro-01/PPE/2025",
                "Analisis komparatif laju pertumbuhan ekonomi daerah, tingkat inflasi, penyerapan tenaga kerja, dan proyeksi PDRB sektoral.",
                "9.1 MB",
                143,
            ),
            (
                "analisis",
                "Analisis",
                "Analisis Spasial Daya Dukung Daya Tampung Lingkungan Hidup (D3TLH) Pringsewu",
                "analisis-spasial-d3tlh-pringsewu-2025",
                2025,
                "Analisis-Spasial-05/IPW/2025",
                "Analisis spasial kesesuaian lahan, ketersediaan air baku, dan daya tampung lingkungan hidup untuk mendukung revisi RTRW.",
                "11.8 MB",
                105,
            ),
        ];

        for (cat, dtype, title, slug, year, doc_no, desc, size_lbl, dl) in defaults {
            create!(RegionalDocument {
                category_slug: *cat,
                doc_type: *dtype,
                title: *title,
                slug: *slug,
                year: *year,
                document_number: *doc_no,
                description: *desc,
                file_size_label: *size_lbl,
                downloads_count: *dl,
                is_published: true,
            })
            .await?;
        }

        Ok(())
    }

    pub async fn seed_laporan_iid_if_empty() -> laravel::Result<()> {
        let count = Self::query()
            .filter(Self::deleted_at.is_null() & Self::category_slug.eq("laporan-iid"))
            .count()
            .await?;
        if count > 0 {
            return Ok(());
        }

        let defaults: &[(&str, &str, &str, i32, &str, &str, &str, &str, i32)] = &[
            (
                "IID",
                "Dokumen Laporan Indeks Inovasi Daerah 2024",
                "laporan-indeks-inovasi-daerah-2024",
                2024,
                "IID-BAPPERIDA-2024",
                "Dokumen resmi laporan hasil pengukuran, evaluasi, dan capaian Indeks Inovasi Daerah (IID) Kabupaten Pringsewu Tahun 2024.",
                "https://drive.google.com/file/d/1qcinWpScltk1uN0Q_X1SfHWaLSz6oFFv/view?usp=drive_link",
                "Google Drive PDF",
                148,
            ),
            (
                "IID",
                "Indeks Inovasi Daerah Kabupaten Pringsewu",
                "dokumen-indeks-inovasi-daerah-pringsewu",
                2025,
                "IID-BAPPERIDA-PSW",
                "Dokumen kompilasi dan rincian data pendukung pengukuran Indeks Inovasi Daerah (IID) Pemerintah Kabupaten Pringsewu.",
                "https://drive.google.com/file/d/1Rvc3Af4y2LI5A0c-z9gxWK9P9cctEeeX/view?usp=drive_link",
                "Google Drive PDF",
                112,
            ),
        ];

        for (dtype, title, slug, year, doc_no, desc, url, size_lbl, dl) in defaults {
            create!(RegionalDocument {
                category_slug: "laporan-iid",
                doc_type: *dtype,
                title: *title,
                slug: *slug,
                year: *year,
                document_number: *doc_no,
                description: *desc,
                file_path: Some((*url).to_owned()),
                file_size_label: *size_lbl,
                downloads_count: *dl,
                is_published: true,
            })
            .await?;
        }

        Ok(())
    }

    pub async fn seed_laporan_idsd_if_empty() -> laravel::Result<()> {
        let count = Self::query()
            .filter(Self::deleted_at.is_null() & Self::category_slug.eq("laporan-idsd"))
            .count()
            .await?;
        if count > 0 {
            return Ok(());
        }

        create!(RegionalDocument {
            category_slug: "laporan-idsd",
            doc_type: "IDSD",
            title: "Laporan Indeks Daya Saing Daerah (IDSD) Kabupaten Pringsewu",
            slug: "laporan-indeks-daya-saing-daerah-pringsewu",
            year: 2024,
            document_number: "IDSD-BAPPERIDA-PSW",
            description: "Dokumen resmi hasil pengukuran dan evaluasi pilar Indeks Daya Saing Daerah (IDSD) Kabupaten Pringsewu oleh Badan Riset dan Inovasi Nasional (BRIN) bersama BAPPERIDA.",
            file_path: Some(
                "https://drive.google.com/file/d/1Rvc3Af4y2LI5A0c-z9gxWK9P9cctEeeX/view?usp=drive_link"
                    .to_owned(),
            ),
            file_size_label: "Google Drive PDF",
            downloads_count: 132,
            is_published: true,
        })
        .await?;

        Ok(())
    }

    pub async fn seed_laporan_ipkd_if_empty() -> laravel::Result<()> {
        let count = Self::query()
            .filter(Self::deleted_at.is_null() & Self::category_slug.eq("laporan-ipkd"))
            .count()
            .await?;
        if count > 0 {
            return Ok(());
        }

        create!(RegionalDocument {
            category_slug: "laporan-ipkd",
            doc_type: "IPKD",
            title: "Laporan Indeks Pengelolaan Keuangan Daerah (IPKD) Kabupaten Pringsewu",
            slug: "laporan-indeks-pengelolaan-keuangan-daerah-pringsewu",
            year: 2024,
            document_number: "IPKD-BAPPERIDA-PSW",
            description: "Dokumen resmi pengukuran kualitas tata kelola, kesesuaian dokumen perencanaan dan penganggaran, transparansi, serta akuntabilitas Indeks Pengelolaan Keuangan Daerah (IPKD) Kabupaten Pringsewu.",
            file_path: Some(
                "https://drive.google.com/file/d/1Rvc3Af4y2LI5A0c-z9gxWK9P9cctEeeX/view?usp=drive_link"
                    .to_owned(),
            ),
            file_size_label: "Google Drive PDF",
            downloads_count: 118,
            is_published: true,
        })
        .await?;

        Ok(())
    }

    pub async fn seed_laporan_lakip_if_empty() -> laravel::Result<()> {
        let count = Self::query()
            .filter(Self::deleted_at.is_null() & Self::category_slug.eq("laporan-lakip"))
            .count()
            .await?;
        if count > 0 {
            return Ok(());
        }

        let items: [(i32, &str, &str, &str, &str, i32); 8] = [
            (
                2025,
                "LAKIP 2025 — Laporan Akuntabilitas Kinerja Instansi Pemerintah",
                "lakip-2025-bapperida-pringsewu",
                "LAKIP-BAPPERIDA-2025",
                "https://drive.google.com/file/d/1A31ipHOCSZ7IDGVDWzu1SREHeo93q1FU/view?usp=drive_link",
                214,
            ),
            (
                2024,
                "LAKIP 2024 — Laporan Akuntabilitas Kinerja Instansi Pemerintah",
                "lakip-2024-bapperida-pringsewu",
                "LAKIP-BAPPERIDA-2024",
                "https://drive.google.com/file/d/1rcA0hHh9jKwcr4aEchIf6NuvNxeiy9Z0/view?usp=drive_link",
                198,
            ),
            (
                2023,
                "LAKIP 2023 — Laporan Akuntabilitas Kinerja Instansi Pemerintah",
                "lakip-2023-bapperida-pringsewu",
                "LAKIP-BAPPERIDA-2023",
                "https://drive.google.com/file/d/1xhX5dBVzyOdwgfh7n0OlClroohDJwfmH/view?usp=drive_link",
                176,
            ),
            (
                2022,
                "LAKIP 2022 — Laporan Akuntabilitas Kinerja Instansi Pemerintah",
                "lakip-2022-bapperida-pringsewu",
                "LAKIP-BAPPERIDA-2022",
                "https://drive.google.com/file/d/1q55uatn8mZH3hEBLeHYyWGKw75WVoFcb/view?usp=drive_link",
                162,
            ),
            (
                2021,
                "LAKIP 2021 — Laporan Akuntabilitas Kinerja Instansi Pemerintah",
                "lakip-2021-bapperida-pringsewu",
                "LAKIP-BAPPERIDA-2021",
                "https://drive.google.com/file/d/1GT3_bK5y4RMSGjt5EKVYfM1yzbnRMbUr/view?usp=drive_link",
                149,
            ),
            (
                2020,
                "LAKIP 2020 — Laporan Akuntabilitas Kinerja Instansi Pemerintah",
                "lakip-2020-bapperida-pringsewu",
                "LAKIP-BAPPERIDA-2020",
                "https://drive.google.com/file/d/1c9V6uev8zbpzt7wCyBTQ6aKyuGeVmRbr/view?usp=drive_link",
                138,
            ),
            (
                2019,
                "LAKIP 2019 — Laporan Akuntabilitas Kinerja Instansi Pemerintah",
                "lakip-2019-bapperida-pringsewu",
                "LAKIP-BAPPERIDA-2019",
                "https://drive.google.com/file/d/1tRYzJ2kPryP0Sj5Vz4iMrEiMNb4QIQPi/view?usp=drive_link",
                121,
            ),
            (
                2018,
                "LAKIP 2018 — Laporan Akuntabilitas Kinerja Instansi Pemerintah",
                "lakip-2018-bapperida-pringsewu",
                "LAKIP-BAPPERIDA-2018",
                "https://drive.google.com/file/d/1un57fCQ0gI3cscSPtqHiaSDP6E63yNJq/view?usp=drive_link",
                114,
            ),
        ];

        for (year, title, slug, doc_num, url, dl) in items {
            create!(RegionalDocument {
                category_slug: "laporan-lakip",
                doc_type: "LAKIP",
                title,
                slug,
                year,
                document_number: doc_num,
                description: format!(
                    "Dokumen resmi Laporan Akuntabilitas Kinerja Instansi Pemerintah (LAKIP) Tahun {year} Badan Perencanaan Pembangunan, Riset dan Inovasi Daerah (BAPPERIDA) Kabupaten Pringsewu."
                ),
                file_path: Some(url.to_owned()),
                file_size_label: "Google Drive PDF",
                downloads_count: dl,
                is_published: true,
            })
            .await?;
        }

        Ok(())
    }
}
