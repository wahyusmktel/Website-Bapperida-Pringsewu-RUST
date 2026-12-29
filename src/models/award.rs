use laravel::model::{create, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model]
pub struct Award {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub year: i32,
    pub award_date: String,
    pub category: String,
    pub organizer: String,
    pub location: Option<String>,
    pub description: String,
    pub image_path: Option<String>,
    #[default]
    pub sort_order: i32,
    #[default]
    pub is_published: bool,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

impl Award {
    pub async fn seed_defaults_if_empty() -> laravel::Result<()> {
        let count = Self::query()
            .filter(Self::deleted_at.is_null())
            .count()
            .await?;
        if count > 0 {
            return Ok(());
        }

        let defaults: &[(&str, &str, i32, &str, &str, &str, &str, &str, &str, i32)] = &[
            (
                "Penghargaan Layanan Kepegawaian & NIP Kategori Terbaik Tahun 2026",
                "penghargaan-layanan-nip-kategori-terbaik-2026",
                2026,
                "2026-03-11",
                "Tata Kelola Pemerintahan",
                "Badan Kepegawaian Negara (BKN) & Pemkab Pringsewu",
                "Kabupaten Pringsewu, Lampung",
                "Apresiasi atas ketepatan waktu, tertib administrasi, dan kualitas tata kelola layanan kepegawaian serta penerbitan NIP di lingkungan BAPPERIDA Kabupaten Pringsewu.",
                "/images/awards/award_ppd_pringsewu.jpg",
                1,
            ),
            (
                "Penghargaan Pembangunan Daerah (PPD) Terbaik I Tingkat Provinsi Lampung",
                "penghargaan-pembangunan-daerah-ppd-terbaik-i-lampung-2025",
                2025,
                "2025-04-18",
                "Perencanaan Pembangunan",
                "Kementerian PPN / Bappenas & Pemprov Lampung",
                "Bandar Lampung",
                "Apresiasi tertinggi atas keterpaduan, konsistensi, dan inovasi perencanaan pembangunan daerah dalam penyusunan RKPD Kabupaten Pringsewu yang selaras dengan sasaran strategis nasional.",
                "/images/awards/award_ppd_pringsewu.jpg",
                2,
            ),
            (
                "Innovative Government Award (IGA) — Predikat Sangat Inovatif",
                "innovative-government-award-iga-sangat-inovatif-2025",
                2025,
                "2025-12-12",
                "Inovasi Daerah",
                "Kementerian Dalam Negeri Republik Indonesia (BSKDN)",
                "Jakarta",
                "Penghargaan nasional atas capaian skor kematangan Indeks Inovasi Daerah (IID) 62,45 melalui penerapan puluhan aplikasi layanan publik dan tata kelola pemerintahan pekon berbasis digital.",
                "/images/awards/award_iga_pringsewu.jpg",
                3,
            ),
            (
                "Akuntabilitas Kinerja Instansi Pemerintah (SAKIP Award) Predikat A",
                "sakip-award-predikat-a-bapperida-2025",
                2025,
                "2025-10-06",
                "Akuntabilitas Kinerja",
                "Kementerian PAN-RB Republik Indonesia",
                "Jakarta",
                "Pengakuan atas keberhasilan BAPPERIDA dalam efisiensi penggunaan anggaran berbasis kinerja, konsistensi pohon kinerja indikator makro, dan akuntabilitas tata kelola birokrasi.",
                "/images/awards/award_ppd_pringsewu.jpg",
                4,
            ),
            (
                "Penghargaan Kinerja Penurunan Prevalensi Stunting Terbaik",
                "penghargaan-kinerja-penurunan-stunting-terbaik-2025",
                2025,
                "2025-08-20",
                "Pembangunan Manusia",
                "BKKBN & Tim Percepatan Penurunan Stunting (TPPS) Pusat",
                "Bandar Lampung",
                "Apresiasi komitmen konvergensi lintas sektor intervensi gizi spesifik dan sensitif di 126 pekon dan 5 kelurahan se-Kabupaten Pringsewu menuju zero new stunting.",
                "/images/awards/award_iga_pringsewu.jpg",
                5,
            ),
            (
                "Opini Wajar Tanpa Pengecualian (WTP) 9 Kali Berturut-turut",
                "opini-wtp-9-kali-berturut-turut-2024",
                2024,
                "2024-05-15",
                "Pengelolaan Keuangan",
                "Badan Pemeriksa Keuangan Republik Indonesia (BPK RI)",
                "Bandar Lampung",
                "Opini audit tertinggi atas Laporan Keuangan Pemerintah Daerah (LKPD) yang menunjukkan transparansi, kepatuhan regulasi, dan akurasi pencatatan aset daerah.",
                "/images/awards/award_ppd_pringsewu.jpg",
                6,
            ),
            (
                "TPID Award — Tim Pengendalian Inflasi Daerah Berprestasi Kawasan Sumatera",
                "tpid-award-kawasan-sumatera-2024",
                2024,
                "2024-06-14",
                "Daya Saing & Perekonomian",
                "Kemenko Bidang Perekonomian & Bank Indonesia",
                "Jakarta",
                "Penghargaan atas inovasi penguatan rantai pasok pangan lokal, operasi pasar murah terpadu, dan kestabilan inflasi daerah yang terjaga di batas aman.",
                "/images/awards/award_iga_pringsewu.jpg",
                7,
            ),
            (
                "Peringkat I Indeks Daya Saing Daerah (IDSD) Klaster Kabupaten Se-Provinsi Lampung",
                "peringkat-i-idsd-provinsi-lampung-2024",
                2024,
                "2024-11-28",
                "Daya Saing & Perekonomian",
                "Badan Riset dan Inovasi Nasional (BRIN)",
                "Jakarta",
                "Capaian pilar produktivitas tenaga kerja, infrastruktur pendukung ekonomi kerakyatan, dan kemudahan berusaha bagi sentra agribisnis dan UMKM Pringsewu.",
                "/images/awards/award_ppd_pringsewu.jpg",
                8,
            ),
            (
                "Anugerah Keterbukaan Informasi Publik (KIP) Kategori Informatif",
                "anugerah-kip-kategori-informatif-2023",
                2023,
                "2023-12-05",
                "Tata Kelola Pemerintahan",
                "Komisi Informasi Provinsi Lampung",
                "Bandar Lampung",
                "Penghargaan tertinggi atas kepatuhan standar layanan informasi publik berkala dan keterbukaan akses dokumen perencanaan melalui portal resmi daerah.",
                "/images/awards/award_iga_pringsewu.jpg",
                9,
            ),
        ];

        for (name, slug, year, date, cat, org, loc, desc, img, order) in defaults {
            create!(Award {
                name: *name,
                slug: *slug,
                year: *year,
                award_date: *date,
                category: *cat,
                organizer: *org,
                location: Some((*loc).to_owned()),
                description: *desc,
                image_path: Some((*img).to_owned()),
                sort_order: *order,
                is_published: true,
            })
            .await?;
        }

        Ok(())
    }
}
