use laravel::model::{create, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model(table = "regional_potentials")]
pub struct RegionalPotential {
    pub id: Uuid,
    pub sector: String,
    pub title: String,
    pub district_name: String,
    pub summary: String,
    pub details: String,
    pub metric_label: Option<String>,
    pub metric_value: Option<String>,
    pub investment_opportunity: Option<String>,
    pub image_path: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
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

#[model(table = "potential_media")]
pub struct PotentialMedia {
    pub id: Uuid,
    pub media_type: String,
    #[default]
    pub sector: String,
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

impl RegionalPotential {
    pub async fn seed_defaults_if_empty() -> laravel::Result<()> {
        let count = Self::query()
            .filter(Self::deleted_at.is_null())
            .count()
            .await?;

        if count == 0 {
            // Data akurat potensi unggulan Kabupaten Pringsewu berdasarkan BPS & profil daerah
            let samples: [(&str, &str, &str, &str, &str, &str, &str, &str, &str, f64, f64, i32); 6] = [
                (
                    "pertanian",
                    "Lumbung Padi Irigasi Teknis & Klaster Padi Organik",
                    "Gadingrejo",
                    "Hamparan sawah irigasi teknis Kabupaten Pringsewu merupakan salah satu lumbung beras surplus utama di Provinsi Lampung, diperkuat pengembangan padi organik bernilai jual tinggi.",
                    "Didukung pasokan irigasi berkelanjutan dari Bendungan Way Sekampung, sentra pertanian di Kecamatan Gadingrejo, Pagelaran, dan Ambarawa mampu panen hingga 2–3 kali setahun. Selain padi konvensional dan organik, komoditas hortikultura, jagung, serta kakao dan kopi robusta di Pardasuka turut menjadi penopang utama PDRB sektor pertanian.",
                    "Kontribusi PDRB Pertanian",
                    "Surplus Beras Daerah",
                    "Hilirisasi beras organik premium, modernisasi penggilingan padi (RMU), dan cold storage hortikultura",
                    "https://images.unsplash.com/photo-1500937386664-56d1dfef3854?auto=format&fit=crop&w=1000&q=80",
                    -5.3685,
                    105.0218,
                    1,
                ),
                (
                    "perikanan",
                    "Sentra Perikanan Budidaya Air Tawar Terbesar Lampung",
                    "Pagelaran",
                    "Kabupaten Pringsewu dikenal luas sebagai pusat budidaya ikan air tawar unggulan Provinsi Lampung dengan komoditas utama nila, lele, gurame, dan ikan mas.",
                    "Didukung kelimpahan sumber daya air dan jaringan irigasi teknis, ribuan pembudidaya di Kecamatan Pagelaran, Ambarawa, dan Sukoharjo mengembangkan kolam air tenang, kolam air deras, hingga sistem minapadi. Produksi perikanan budidaya Pringsewu memasok kebutuhan lokal Lampung hingga pasar luar provinsi.",
                    "Komoditas Utama",
                    "Nila, Lele, Gurame & Mas",
                    "Industri pakan ikan mandiri, pengolahan fillet/frozen fish, serta pemasaran rantai dingin (cold chain)",
                    "https://images.unsplash.com/photo-1544551763-46a013bb70d5?auto=format&fit=crop&w=1000&q=80",
                    -5.3412,
                    104.9385,
                    2,
                ),
                (
                    "umkm",
                    "Klaster UMKM Pangan, Kriya & Wastra Tapis Pringsewu",
                    "Pringsewu",
                    "Lebih dari 11.200 unit UMKM aktif menggerakkan ekonomi kerakyatan melalui kuliner olahan pangan, keripik khas, kerajinan bambu, konveksi, dan tenun Tapis Lampung.",
                    "Kawasan perkotaan Pringsewu, Gadingrejo, dan Sukoharjo menjadi pusat pertumbuhan industri kreatif dan perdagangan lokal. Pemerintah daerah terus mendorong sertifikasi halal/PIRT, pembiayaan inklusif, serta digitalisasi pemasaran produk UMKM agar menembus pasar nasional.",
                    "Pelaku UMKM Aktif",
                    "11.215+ Unit Usaha",
                    "Pengembangan rumah kemasan, pusat oleh-oleh terpadu, dan kemitraan ritel modern produk olahan lokal",
                    "/images/hero/hero_tugu_gajah.jpg",
                    -5.3572,
                    104.9804,
                    3,
                ),
                (
                    "pariwisata",
                    "Kawasan Strategis & Agrowisata Bendungan Way Sekampung",
                    "Pagelaran",
                    "Proyek Strategis Nasional Bendungan Way Sekampung menghadirkan panorama perairan megah yang berpotensi besar dikembangkan menjadi destinasi agrowisata dan ekowisata unggulan.",
                    "Selain fungsi utama pengendalian banjir dan irigasi seluas 55.373 hektare, kawasan sekitar Bendungan Way Sekampung di Pekon Bumiratu memiliki lanskap perbukitan hijau yang ideal untuk pengembangan wisata perairan, pusat kuliner ikan bakar khas Pringsewu, dan penginapan ramah lingkungan.",
                    "Cakupan Irigasi & Wisata",
                    "55.373 Ha Layanan",
                    "Pengembangan kawasan wisata terpadu, dermaga wisata air, kuliner tepi waduk, dan homestay masyarakat",
                    "/images/hero/hero_way_sekampung.jpg",
                    -5.3025,
                    104.9203,
                    4,
                ),
                (
                    "pariwisata",
                    "Wisata Sejarah & Alam Talang Indah Pajaresuk",
                    "Pringsewu",
                    "Destinasi unggulan yang memadukan cagar jembatan irigasi peninggalan kolonial (Talang) dengan wisata alam perbukitan dan ruang edukasi keluarga.",
                    "Terletak dekat pusat Kota Pringsewu di Pekon Pajaresuk, Talang Indah menawarkan pemandangan hijau persawahan, jembatan talang bersejarah, spot swafoto, serta jalur wisata alam yang ramai dikunjungi wisatawan lokal maupun dari Bandar Lampung.",
                    "Aksesibilitas",
                    "10 Menit dari Pusat Kota",
                    "Revitalisasi area kuliner UMKM, fasilitas wisata edukasi sejarah, dan penataan parkir wisata",
                    "/images/hero/hero_welcome_arch.jpg",
                    -5.3496,
                    104.9562,
                    5,
                ),
                (
                    "pariwisata",
                    "Panorama Dataran Tinggi Bukit Pangonan",
                    "Pringsewu",
                    "Destinasi rekreasi keluarga di dataran tinggi yang menyuguhkan panorama terbuka Kabupaten Pringsewu, taman bunga, dan udara perbukitan yang asri.",
                    "Bukit Pangonan menjadi salah satu magnet wisata alam dan rekreasi keluarga favorit di Pringsewu yang turut menggerakkan perekonomian masyarakat sekitar melalui layanan kuliner, suvenir, dan pengelolaan wisata berbasis pekon.",
                    "Daya Tarik Utama",
                    "Wisata Alam & Keluarga",
                    "Pengembangan glamping ramah lingkungan, kafe panorama bukit, dan paket ekowisata desa",
                    "https://images.unsplash.com/photo-1501785888041-af3ef285b470?auto=format&fit=crop&w=1000&q=80",
                    -5.3368,
                    104.9615,
                    6,
                ),
            ];

            for (
                sector,
                title,
                district_name,
                summary,
                details,
                metric_label,
                metric_value,
                investment_opportunity,
                image_path,
                lat,
                lng,
                sort_order,
            ) in samples
            {
                create!(Self {
                    sector,
                    title,
                    district_name,
                    summary,
                    details,
                    metric_label: Some(metric_label.to_owned()),
                    metric_value: Some(metric_value.to_owned()),
                    investment_opportunity: Some(investment_opportunity.to_owned()),
                    image_path: Some(image_path.to_owned()),
                    latitude: Some(lat),
                    longitude: Some(lng),
                    sort_order,
                    is_active: true,
                })
                .await?;
            }
        }

        PotentialMedia::seed_defaults_if_empty().await?;
        Ok(())
    }
}

impl PotentialMedia {
    pub async fn seed_defaults_if_empty() -> laravel::Result<()> {
        let count = Self::query()
            .filter(Self::deleted_at.is_null())
            .count()
            .await?;

        if count > 0 {
            return Ok(());
        }

        // Video Embed YouTube (Profil & Potensi Kabupaten Pringsewu) + Galeri Foto
        let videos: [(&str, &str, &str, &str, i32); 2] = [
            (
                "pariwisata",
                "Pesona & Potensi Pembangunan Kabupaten Pringsewu",
                "Visualisasi potensi unggulan pertanian, Bendungan Way Sekampung, dan pariwisata Kabupaten Pringsewu.",
                "https://www.youtube.com/watch?v=aqz-KE-bpKQ",
                1,
            ),
            (
                "pertanian",
                "Optimalisasi Bendungan Way Sekampung untuk Lumbung Pangan",
                "Dampak strategis irigasi teknis Way Sekampung bagi sektor pertanian dan perikanan air tawar Pringsewu.",
                "https://www.youtube.com/watch?v=ScMzIvxBSi4",
                2,
            ),
        ];

        for (sector, title, caption, yt, sort_order) in videos {
            create!(Self {
                media_type: "video",
                sector,
                title,
                caption: Some(caption.to_owned()),
                youtube_url: Some(yt.to_owned()),
                image_path: None,
                sort_order,
                is_active: true,
            })
            .await?;
        }

        let photos: [(&str, &str, &str, &str, i32); 4] = [
            (
                "pariwisata",
                "Bendungan Way Sekampung, Pagelaran",
                "Kawasan strategis irigasi teknis & agrowisata air Kabupaten Pringsewu.",
                "/images/hero/hero_way_sekampung.jpg",
                1,
            ),
            (
                "pariwisata",
                "Tugu Selamat Datang Pringsewu",
                "Gerbang ikonik bambu bermahkota Siger Emas Lampung di Kecamatan Gadingrejo.",
                "/images/hero/hero_welcome_arch.jpg",
                2,
            ),
            (
                "umkm",
                "Tugu Gajah Angkat Besi & Pusat Kota",
                "Ikon prestasi daerah sekaligus koridor utama perdagangan & UMKM Pringsewu.",
                "/images/hero/hero_tugu_gajah.jpg",
                3,
            ),
            (
                "pertanian",
                "Hamparan Sawah Produktif Pringsewu",
                "Lumbung padi berkelanjutan penopang ketahanan pangan Provinsi Lampung.",
                "https://images.unsplash.com/photo-1500937386664-56d1dfef3854?auto=format&fit=crop&w=1000&q=80",
                4,
            ),
        ];

        for (sector, title, caption, img, sort_order) in photos {
            create!(Self {
                media_type: "photo",
                sector,
                title,
                caption: Some(caption.to_owned()),
                youtube_url: None,
                image_path: Some(img.to_owned()),
                sort_order,
                is_active: true,
            })
            .await?;
        }

        Ok(())
    }
}
