use laravel::model::{create, model};
use laravel::str::Uuid;
use laravel::time::{Timestamp, ToSpan};

#[model(table = "agendas")]
pub struct Agenda {
    pub id: Uuid,
    pub title: String,
    pub slug: String,
    pub category: String,
    pub organizer: String,
    pub location: String,
    pub maps_url: Option<String>,
    pub summary: String,
    pub description: String,
    pub start_at: Timestamp,
    pub end_at: Timestamp,
    #[default]
    pub is_published: bool,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

impl Agenda {
    pub fn status_at(&self, now: Timestamp) -> &'static str {
        if now < self.start_at {
            "upcoming"
        } else if now <= self.end_at {
            "ongoing"
        } else {
            "completed"
        }
    }

    pub async fn seed_defaults_if_empty() -> laravel::Result<()> {
        let count = Self::query()
            .filter(Self::deleted_at.is_null())
            .count()
            .await?;

        if count > 0 {
            return Ok(());
        }

        let now = laravel::now();

        // 8 agenda sampel realistis BAPPERIDA Kab. Pringsewu:
        // 2 sedang berjalan (ongoing), 3 akan datang (upcoming) => total 5 agenda aktif di Beranda,
        // ditambah 3 agenda selesai (completed) untuk tampilan Timeline lengkap di /agenda.
        let samples: [(&str, &str, &str, &str, &str, Option<&str>, &str, &str, i64, i64); 8] = [
            (
                "Forum Verifikasi Rancangan Awal RKPD Kabupaten Pringsewu Tahun 2027",
                "forum-verifikasi-rancangan-awal-rkpd-pringsewu-2027",
                "PPE",
                "Bidang Perencanaan, Pengendalian & Evaluasi (PPE)",
                "Aula Utama BAPPERIDA Kabupaten Pringsewu, Komplek Perkantoran Pemda",
                Some("https://maps.app.goo.gl/dRhFrkzwfKyPEmFA7"),
                "Verifikasi keselarasan usulan program prioritas perangkat daerah bersama tim perencana BAPPERIDA untuk penyempurnaan Ranwal RKPD 2027.",
                "Forum Verifikasi Rancangan Awal RKPD Kabupaten Pringsewu Tahun 2027 mempertemukan seluruh Kepala Subbagian Perencanaan Perangkat Daerah dan tim teknis Bidang PPE.\n\nAgenda pembahasan meliputi penajaman indikator kinerja utama (IKU), sinkronisasi pagu indikatif berbasis prioritas daerah, serta pemetaan proyek strategis daerah yang mendukung pertumbuhan ekonomi inklusif.\n\n> \"Setiap usulan program perangkat daerah harus terukur dampaknya bagi pelayanan dasar dan kesejahteraan masyarakat pekon di Kabupaten Pringsewu.\" — Kepala BAPPERIDA Kabupaten Pringsewu",
                -2,
                6,
            ),
            (
                "Klinik Pendampingan Proposal Kompetisi Inovasi Daerah (KID) Pringsewu 2026",
                "klinik-pendampingan-proposal-kid-pringsewu-2026",
                "RIDA",
                "Bidang Riset dan Inovasi Daerah (RIDA)",
                "Ruang Rapat Inovasi Lt. 2 BAPPERIDA Kabupaten Pringsewu & Zoom Meeting",
                Some("https://maps.app.goo.gl/dRhFrkzwfKyPEmFA7"),
                "Sesi konsultasi dan bedah kelengkapan 20 indikator kematangan inovasi daerah bagi OPD, Puskesmas, Sekolah, dan inovator masyarakat.",
                "Bidang Riset dan Inovasi Daerah membuka klinik pendampingan langsung selama dua hari penuh guna membantu para inovator menyusun profil inovasi, video singkat implementasi, dan bukti dukung regulasi.\n\nMelalui pendampingan intensif ini, diharapkan kualitas proposal inovasi Kabupaten Pringsewu semakin matang sehingga mampu mempertahankan predikat Kabupaten Sangat Inovatif pada penilaian Kemendagri RI.",
                -4,
                28,
            ),
            (
                "Rapat Koordinasi Tim Percepatan Penurunan Stunting (TPPS) Semester I",
                "rakor-tpps-percepatan-penurunan-stunting-semester-1",
                "PPM",
                "Bidang Pemerintahan dan Pembangunan Manusia (PPM)",
                "Ruang Rapat Utama Sekretariat Daerah Kabupaten Pringsewu",
                Some("https://maps.app.goo.gl/dRhFrkzwfKyPEmFA7"),
                "Evaluasi capaian 8 aksi konvergensi stunting, sinkronisasi data keluarga berisiko, dan rencana intervensi gizi terpadu di 9 kecamatan.",
                "Rapat Koordinasi TPPS dipimpin bersama jajaran pimpinan daerah untuk mengevaluasi progres intervensi spesifik dan sensitif pada pekon lokus prioritas.\n\nPeserta rapat mencakup Dinas Kesehatan, Dinas Pemberdayaan Masyarakat Pekon, Dinas PUPR, Camat se-Kabupaten Pringsewu, serta mitra perguruan tinggi pendamping.",
                48,
                53,
            ),
            (
                "Focus Group Discussion (FGD) Peta Jalan Hilirisasi Pertanian & UMKM Pangan",
                "fgd-peta-jalan-hilirisasi-pertanian-umkm-pangan-pringsewu",
                "PSDA",
                "Bidang Perekonomian dan Sumber Daya Alam (PSDA)",
                "Gedung Graha Pemuda & UMKM Kabupaten Pringsewu",
                Some("https://maps.app.goo.gl/dRhFrkzwfKyPEmFA7"),
                "Diskusi terfokus penyusunan strategi peningkatan nilai tambah komoditas beras, kakao, dan hortikultura unggulan Pringsewu.",
                "Bidang Perekonomian dan Sumber Daya Alam menghadirkan akademisi, gabungan kelompok tani (Gapoktan), pelaku UMKM olahan pangan, serta perbankan daerah.\n\nFGD bertujuan memetakan hambatan rantai pasok pascapanen, standardisasi kemasan, akses pembiayaan lunak, dan perluasan jaringan pemasaran produk unggulan Kabupaten Pringsewu.",
                120,
                126,
            ),
            (
                "Rapat Sinkronisasi Tata Ruang Kawasan Strategis Bendungan Way Sekampung",
                "sinkronisasi-tata-ruang-kawasan-strategis-way-sekampung",
                "IPW",
                "Bidang Infrastruktur dan Pengembangan Wilayah (IPW)",
                "Balai Pertemuan Kawasan Bendungan Way Sekampung, Pagelaran",
                Some("https://maps.app.goo.gl/dRhFrkzwfKyPEmFA7"),
                "Penyelarasan rencana detail tata ruang (RDTR), konektivitas jalan akses, dan zona konservasi air di sekitar Bendungan Way Sekampung.",
                "Kegiatan sinkronisasi lapangan dan rapat teknis ini melibatkan Balai Besar Wilayah Sungai (BBWS), Dinas PUPR, Dinas Pariwisata, dan Pemerintah Kecamatan Pagelaran.\n\nFokus utama meliputi pengamanan sempadan waduk, optimalisasi jaringan irigasi teknis, dan penataan zona ekonomi agrowisata masyarakat yang ramah lingkungan.",
                216,
                222,
            ),
            (
                "Evaluasi Pengendalian Capaian Kinerja Perangkat Daerah Triwulan IV",
                "evaluasi-pengendalian-capaian-kinerja-opd-triwulan-4",
                "PPE",
                "Bidang Perencanaan, Pengendalian & Evaluasi (PPE)",
                "Aula BAPPERIDA Kabupaten Pringsewu",
                Some("https://maps.app.goo.gl/dRhFrkzwfKyPEmFA7"),
                "Review realisasi fisik dan keuangan seluruh perangkat daerah sebagai bahan penyusunan laporan kinerja tahunan daerah.",
                "Evaluasi menyeluruh terhadap capaian realisasi program dan kegiatan perangkat daerah guna memastikan target kinerja tahun berjalan terpenuhi secara akuntabel dan tepat sasaran.\n\nHasil evaluasi menjadi masukan penting dalam penyusunan dokumen LKPJ dan penyempurnaan perencanaan tahun anggaran berikutnya.",
                -78,
                -72,
            ),
            (
                "Workshop Penyusunan Arsitektur Data & Integrasi Satu Data Pringsewu",
                "workshop-arsitektur-data-satu-data-pringsewu",
                "UMUM",
                "Sekretariat BAPPERIDA & Diskominfo Kabupaten Pringsewu",
                "Lab Komputer & Ruang Rapat Utama BAPPERIDA Pringsewu",
                Some("https://maps.app.goo.gl/dRhFrkzwfKyPEmFA7"),
                "Peningkatan kapasitas walidata dan produsen data sektoral dalam standardisasi metadata dan interoperabilitas portal Satu Data.",
                "Workshop teknis bagi operator data seluruh perangkat daerah untuk menyamakan standar metadata, kode referensi wilayah, serta mekanisme verifikasi data sektoral.\n\nKetersediaan data yang akurat dan mutakhir menjadi fondasi perencanaan pembangunan berbasis bukti (evidence-based planning) di Kabupaten Pringsewu.",
                -216,
                -210,
            ),
            (
                "Seminar Hasil Kajian Indeks Daya Saing Daerah (IDSD) Kabupaten Pringsewu",
                "seminar-hasil-kajian-idsd-kabupaten-pringsewu",
                "RIDA",
                "Bidang Riset dan Inovasi Daerah (RIDA)",
                "Hotel Regency Pringsewu",
                Some("https://maps.app.goo.gl/dRhFrkzwfKyPEmFA7"),
                "Pemaparan hasil pengukuran 12 pilar daya saing daerah bersama tim peneliti BRIN dan akademisi perguruan tinggi Lampung.",
                "Seminar hasil kajian IDSD membedah kekuatan dan tantangan Kabupaten Pringsewu pada pilar sumber daya manusia, pasar tenaga kerja, infrastruktur, adopsi TIK, dan kapabilitas inovasi.\n\nRekomendasi kebijakan dari seminar ini diintegrasikan langsung ke dalam dokumen perencanaan strategis daerah.",
                -408,
                -402,
            ),
        ];

        for (title, slug, category, organizer, location, maps_url, summary, description, start_offset_hours, end_offset_hours) in samples {
            let start_ts: Timestamp = (now.clone() + start_offset_hours.hours()).into();
            let end_ts: Timestamp = (now.clone() + end_offset_hours.hours()).into();

            create!(Agenda {
                title,
                slug,
                category,
                organizer,
                location,
                maps_url: maps_url.map(|s| s.to_owned()),
                summary,
                description,
                start_at: start_ts,
                end_at: end_ts,
                is_published: true,
            })
            .await?;
        }

        Ok(())
    }
}
