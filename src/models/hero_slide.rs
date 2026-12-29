use laravel::model::{create, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model]
pub struct HeroSlide {
    pub id: Uuid,
    pub tag: String,
    pub title: String,
    pub highlight: String,
    pub description: String,
    pub landmark: String,
    pub landmark_subtitle: Option<String>,
    pub landmark_badge: String,
    pub image_path: String,
    pub primary_cta_label: Option<String>,
    pub primary_cta_href: Option<String>,
    pub secondary_cta_label: Option<String>,
    pub secondary_cta_href: Option<String>,
    pub quick_stat_label: Option<String>,
    pub quick_stat_value: Option<String>,
    pub quick_stat_desc: Option<String>,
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

impl HeroSlide {
    pub async fn seed_defaults_if_empty() -> laravel::Result<()> {
        let count = Self::query()
            .filter(Self::deleted_at.is_null())
            .count()
            .await?;

        if count > 0 {
            return Ok(());
        }

        create!(HeroSlide {
            tag: "Pemerintah Kabupaten Pringsewu • BAPPERIDA",
            title: "Merencanakan Pembangunan,",
            highlight: "Menggerakkan Riset & Inovasi",
            description: "Portal resmi Badan Perencanaan Pembangunan, Riset dan Inovasi Daerah Kabupaten Pringsewu. Akses dokumen kebijakan daerah (RPJMD/RKPD), riset tematik, publikasi 6 bidang, dan pantau indeks capaian daerah.",
            landmark: "Tugu Selamat Datang Pringsewu",
            landmark_subtitle: Some("Gerbang Ikonik Bambu Bermahkota Siger Emas Lampung".to_owned()),
            landmark_badge: "Ikon Selamat Datang",
            image_path: "/images/hero/hero_welcome_arch.jpg",
            primary_cta_label: Some("Unduh Dokumen RKPD".to_owned()),
            primary_cta_href: Some("/dokumen".to_owned()),
            secondary_cta_label: Some("Layanan & Aspirasi".to_owned()),
            secondary_cta_href: Some("/layanan".to_owned()),
            quick_stat_label: Some("Indeks Inovasi Daerah".to_owned()),
            quick_stat_value: Some("62.45".to_owned()),
            quick_stat_desc: Some("Sangat Inovatif".to_owned()),
            sort_order: 1,
            is_active: true,
        })
        .await?;

        create!(HeroSlide {
            tag: "Ketangguhan & Semangat Gotong Royong",
            title: "Harmoni Pembangunan Tangguh,",
            highlight: "Pringsewu Berprestasi Dunia",
            description: "Menumbuhkan pembangunan manusia unggul, penguatan ekonomi kerakyatan, serta ketangguhan daerah yang berdaya saing global terinspirasi kejayaan atlet angkat besi kebanggaan Pringsewu.",
            landmark: "Tugu Gajah Angkat Besi",
            landmark_subtitle: Some("Monumen Simbol Kejayaan Atlet & Gotong Royong Pringsewu".to_owned()),
            landmark_badge: "Ikon Prestasi Daerah",
            image_path: "/images/hero/hero_tugu_gajah.jpg",
            primary_cta_label: Some("Lihat Indeks Capaian".to_owned()),
            primary_cta_href: Some("#indeks-section".to_owned()),
            secondary_cta_label: Some("Publikasi Riset & Berita".to_owned()),
            secondary_cta_href: Some("/berita".to_owned()),
            quick_stat_label: Some("Daya Saing Daerah".to_owned()),
            quick_stat_value: Some("3.42".to_owned()),
            quick_stat_desc: Some("Kategori Tinggi".to_owned()),
            sort_order: 2,
            is_active: true,
        })
        .await?;

        create!(HeroSlide {
            tag: "Infrastruktur Strategis & Lingkungan Lestari",
            title: "Pengelolaan Ruang & Ketahanan Pangan,",
            highlight: "Masa Depan Berkelanjutan",
            description: "Optimalisasi tata ruang terpadu, konservasi sumber daya air, dan kedaulatan pangan berkelanjutan melalui Bendungan Way Sekampung untuk kemakmuran generasi kini dan masa depan.",
            landmark: "Bendungan Way Sekampung",
            landmark_subtitle: Some("Kedaulatan Irigasi Pertanian & Daya Air Kabupaten Pringsewu".to_owned()),
            landmark_badge: "Proyek Strategis Nasional",
            image_path: "/images/hero/hero_way_sekampung.jpg",
            primary_cta_label: Some("Kajian Perencanaan".to_owned()),
            primary_cta_href: Some("/dokumen".to_owned()),
            secondary_cta_label: Some("Survei Kepuasan (IKM)".to_owned()),
            secondary_cta_href: Some("/layanan".to_owned()),
            quick_stat_label: Some("Pengelolaan Keuangan (IPKD)".to_owned()),
            quick_stat_value: Some("84.10".to_owned()),
            quick_stat_desc: Some("Sangat Baik".to_owned()),
            sort_order: 3,
            is_active: true,
        })
        .await?;

        Ok(())
    }
}
