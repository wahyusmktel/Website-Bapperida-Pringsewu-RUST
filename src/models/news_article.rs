use laravel::model::{create, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::time::ToSpan;

use crate::models::NewsCategory;

#[model]
pub struct NewsArticle {
    pub id: Uuid,
    pub category_id: Uuid,
    pub title: String,
    pub slug: String,
    pub excerpt: String,
    pub content: String,
    pub featured_image: Option<String>,
    pub meta_description: Option<String>,
    #[default]
    pub views_count: i32,
    #[default]
    pub is_published: bool,
    #[default]
    pub is_featured: bool,
    #[default]
    pub show_in_hero_slider: bool,
    #[default]
    pub allow_comments: bool,
    pub published_at: Option<Timestamp>,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

impl NewsArticle {
    pub async fn seed_defaults_if_empty() -> laravel::Result<()> {
        let categories = NewsCategory::seed_defaults_if_empty().await?;
        let count = Self::query()
            .filter(Self::deleted_at.is_null())
            .count()
            .await?;

        if count > 0 {
            return Ok(());
        }

        let cat_id = |slug: &str| -> Uuid {
            categories
                .iter()
                .find(|c| c.slug == slug)
                .map(|c| c.id)
                .unwrap_or_else(|| categories[0].id)
        };

        let now = laravel::now();

        // 10 berita sampel mencakup seluruh 6 bidang (UMUM, PPE, PPM, PSDA, IPW, RIDA)
        let samples: [(&str, &str, &str, &str, &str, &str, i32, bool, i64); 10] = [
            (
                "ppe",
                "Musrenbang RKPD Kabupaten Pringsewu 2027: Sinkronisasi Prioritas Pembangunan Berkelanjutan",
                "musrenbang-rkpd-kabupaten-pringsewu-2027-sinkronisasi-prioritas-pembangunan",
                "BAPPERIDA Kabupaten Pringsewu menggelar Musrenbang RKPD 2027 guna menyelaraskan usulan masyarakat pekon, perangkat daerah, dan arah kebijakan nasional.",
                "Musyawarah Perencanaan Pembangunan (Musrenbang) RKPD Kabupaten Pringsewu Tahun 2027 dilaksanakan secara kolaboratif bersama seluruh perangkat daerah, camat, akademisi, dan tokoh masyarakat. Fokus utama diarahkan pada peningkatan kualitas layanan dasar, penguatan ekonomi lokal berbasis pertanian, serta pembangunan infrastruktur berkelanjutan.",
                "/images/hero/hero_welcome_arch.jpg",
                482,
                true,
                0,
            ),
            (
                "rida",
                "Peluncuran Kompetisi Inovasi Daerah (KID) Pringsewu 2026: Ruang Riset dan Gagasan Solutif",
                "peluncuran-kompetisi-inovasi-daerah-kid-pringsewu-2026",
                "Bidang Riset dan Inovasi Daerah mengajak perangkat daerah, pelajar, mahasiswa, dan komunitas melahirkan inovasi pelayanan publik berdampak nyata.",
                "Kompetisi Inovasi Daerah (KID) Kabupaten Pringsewu 2026 resmi dibuka sebagai wadah kolaborasi riset terapan dan inovasi tata kelola pemerintahan. Seluruh inovasi terpilih akan didampingi langsung oleh Bidang RIDA untuk peningkatan Indeks Inovasi Daerah (IID) di tingkat nasional.",
                "https://images.unsplash.com/photo-1581091226825-a6a2a5aee158?auto=format&fit=crop&w=1000&q=80",
                415,
                true,
                1,
            ),
            (
                "ipw",
                "Optimalisasi Pemanfaatan Bendungan Way Sekampung untuk Ketahanan Air dan Kawasan Agrowisata",
                "optimalisasi-bendungan-way-sekampung-ketahanan-air-agrowisata",
                "Bidang IPW mematangkan rencana tata ruang kawasan sekitar Bendungan Way Sekampung guna mendukung irigasi modern dan pertumbuhan ekonomi wilayah.",
                "Kajian pengembangan wilayah strategis Bendungan Way Sekampung menekankan keseimbangan antara fungsi konservasi sumber daya air, jaringan irigasi teknis pertanian, dan pengembangan koridor agrowisata terpadu di Kabupaten Pringsewu.",
                "/images/hero/hero_way_sekampung.jpg",
                364,
                false,
                2,
            ),
            (
                "ppm",
                "Aksi Konvergensi Percepatan Penurunan Stunting Terpadu di 9 Kecamatan Kabupaten Pringsewu",
                "aksi-konvergensi-percepatan-penurunan-stunting-pringsewu",
                "Bidang PPM memperkuat koordinasi lintas sektor bersama Dinas Kesehatan, OPD terkait, dan kader posyandu dalam pemantauan gizi keluarga berisiko.",
                "Tim Percepatan Penurunan Stunting (TPPS) yang dikoordinasikan Bidang Pemerintahan dan Pembangunan Manusia BAPPERIDA melakukan evaluasi cakupan intervensi spesifik dan sensitif di seluruh pekon lokus prioritas agar target prevalensi stunting tercapai secara terukur.",
                "https://images.unsplash.com/photo-1576091160550-2173dba999ef?auto=format&fit=crop&w=1000&q=80",
                318,
                false,
                3,
            ),
            (
                "psda",
                "Penguatan Ketahanan Pangan Melalui Hilirisasi Komoditas Beras, Kakao, dan Hortikultura Unggulan",
                "penguatan-ketahanan-pangan-hilirisasi-komoditas-pertanian-pringsewu",
                "Bidang PSDA merumuskan peta jalan hilirisasi pertanian dan pemberdayaan UMKM pangan lokal untuk memperluas akses pasar petani Pringsewu.",
                "Dalam rangka menjaga stabilitas pasokan pangan dan meningkatkan nilai tambah produk petani lokal, Bidang Perekonomian dan Sumber Daya Alam menyusun langkah strategis penguatan rantai pasok komoditas beras, kakao, kopi, serta produk olahan UMKM unggulan.",
                "https://images.unsplash.com/photo-1500937386664-56d1dfef3854?auto=format&fit=crop&w=1000&q=80",
                289,
                false,
                4,
            ),
            (
                "umum",
                "Implementasi e-SAKIP Terintegrasi Dorong Transparansi dan Akuntabilitas Kinerja BAPPERIDA",
                "implementasi-esakip-terintegrasi-transparansi-kinerja-bapperida",
                "Sekretariat BAPPERIDA mengoptimalkan tata kelola pelaporan kinerja berbasis digital guna mempertahankan predikat SAKIP A secara berkelanjutan.",
                "Melalui pembaruan sistem pelaporan kinerja instansi pemerintah berbasis elektronik, Sekretariat BAPPERIDA Kabupaten Pringsewu memastikan setiap program, indikator capaian, dan penyerapan anggaran terpantau secara akuntabel dan tepat waktu.",
                "https://images.unsplash.com/photo-1577495508048-b635879837f1?auto=format&fit=crop&w=1000&q=80",
                245,
                false,
                5,
            ),
            (
                "ppe",
                "Evaluasi Capaian Indikator Makro RPJMD: Pertumbuhan Ekonomi dan IPM Pringsewu Terus Menguat",
                "evaluasi-capaian-indikator-makro-rpjmd-pringsewu",
                "Rapat evaluasi triwulanan Bidang PPE mencatat tren positif pada Indeks Pembangunan Manusia (IPM) serta realisasi program prioritas daerah.",
                "Bidang Perencanaan, Pengendalian, dan Evaluasi Pembangunan Daerah memaparkan hasil evaluasi kinerja makro daerah yang menunjukkan peningkatan kualitas pendidikan, kesehatan, dan daya beli masyarakat sejalan dengan sasaran RPJMD.",
                "https://images.unsplash.com/photo-1454165804606-c3d57bc86b40?auto=format&fit=crop&w=1000&q=80",
                231,
                false,
                6,
            ),
            (
                "ipw",
                "Revisi RTRW Kabupaten Pringsewu Lindungi Lahan Pertanian Pangan Berkelanjutan (LP2B)",
                "revisi-rtrw-kabupaten-pringsewu-lindungi-lp2b",
                "Penataan ruang wilayah diarahkan untuk memberi kepastian investasi ramah lingkungan sekaligus menjaga luasan sawah produktif daerah.",
                "Proses peninjauan kembali Rencana Tata Ruang Wilayah (RTRW) Kabupaten Pringsewu melibatkan pemetaan spasial presisi guna menyeimbangkan pengembangan kawasan permukiman, industri hijau, serta perlindungan Lahan Pertanian Pangan Berkelanjutan.",
                "https://images.unsplash.com/photo-1486406146926-c627a92ad1ab?auto=format&fit=crop&w=1000&q=80",
                214,
                false,
                7,
            ),
            (
                "psda",
                "Pengembangan Klaster UMKM Kreatif dan Promosi Wastra Tapis Khas Kabupaten Pringsewu",
                "pengembangan-klaster-umkm-kreatif-tapis-pringsewu",
                "Sinergi permodalan, digitalisasi pemasaran, dan kurasi produk kerajinan Tapis menjadi penggerak baru ekonomi kreatif masyarakat.",
                "BAPPERIDA melalui Bidang PSDA bersama perangkat daerah pembina koperasi dan UMKM memfasilitasi pemetaan klaster ekonomi kreatif daerah agar pengrajin lokal mampu menembus pasar regional dan nasional.",
                "/images/hero/hero_tugu_gajah.jpg",
                198,
                false,
                8,
            ),
            (
                "rida",
                "Forum Riset Daerah Bersama Perguruan Tinggi Bahas Pemanfaatan Satu Data Pringsewu",
                "forum-riset-daerah-perguruan-tinggi-satu-data-pringsewu",
                "Kolaborasi akademisi dan perencana daerah mempercepat pemanfaatan data sektoral terintegrasi untuk perumusan kebijakan berbasis bukti.",
                "Bidang Riset dan Inovasi Daerah menyelenggarakan Forum Riset Daerah bersama perwakilan perguruan tinggi di Provinsi Lampung. Kegiatan ini menghasilkan rekomendasi pemanfaatan portal Satu Data Pringsewu sebagai basis analisis kebijakan publik yang akurat.",
                "https://images.unsplash.com/photo-1522071820081-009f0129c71c?auto=format&fit=crop&w=1000&q=80",
                176,
                false,
                9,
            ),
        ];

        for (cat_slug, title, slug, excerpt, content, image, views, is_featured, days_ago) in samples {
            let published_ts: Timestamp = (now.clone() - days_ago.days()).into();
            create!(NewsArticle {
                category_id: cat_id(cat_slug),
                title,
                slug,
                excerpt,
                content,
                featured_image: Some(image.to_owned()),
                meta_description: Some(excerpt.to_owned()),
                views_count: views,
                is_published: true,
                is_featured,
                published_at: Some(published_ts),
            })
            .await?;
        }

        Ok(())
    }
}
