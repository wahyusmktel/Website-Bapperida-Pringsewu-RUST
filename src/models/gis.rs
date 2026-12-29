use laravel::model::{create, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model(table = "gis_districts")]
pub struct GisDistrict {
    pub id: Uuid,
    pub name: String,
    #[default]
    pub population: i32,
    #[default]
    pub area_km2: f64,
    #[default]
    pub villages_count: i32,
    #[default]
    pub poverty_rate: f64,
    #[default]
    pub road_good_percent: f64,
    #[default]
    pub stunting_rate: f64,
    #[default]
    pub featured_potential: String,
    #[default]
    pub data_year: i32,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

#[model(table = "gis_points")]
pub struct GisPoint {
    pub id: Uuid,
    pub name: String,
    pub category: String,
    pub district_name: String,
    pub latitude: f64,
    pub longitude: f64,
    #[default]
    pub address: String,
    pub description: Option<String>,
    #[default]
    pub is_active: bool,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

impl GisDistrict {
    pub async fn seed_defaults_if_empty() -> laravel::Result<()> {
        let count = Self::query()
            .filter(Self::deleted_at.is_null())
            .count()
            .await?;

        if count == 0 {
            // 9 Kecamatan Resmi Kabupaten Pringsewu (nama cocok dengan nm_kecamatan di kecamatan.geojson)
            let districts: [(&str, i32, f64, i32, f64, f64, f64, &str); 9] = [
                (
                    "Pringsewu",
                    82450,
                    53.29,
                    15,
                    7.42,
                    88.5,
                    11.8,
                    "Pusat perdagangan, jasa, pendidikan & UMKM perkotaan",
                ),
                (
                    "Gadingrejo",
                    79320,
                    85.71,
                    23,
                    8.15,
                    86.2,
                    12.6,
                    "Lumbung padi, pertanian pangan & koridor industri ringan",
                ),
                (
                    "Pagelaran",
                    54810,
                    72.47,
                    22,
                    9.38,
                    83.4,
                    13.9,
                    "Bendungan Way Sekampung, irigasi teknis & perikanan air tawar",
                ),
                (
                    "Sukoharjo",
                    52190,
                    72.97,
                    16,
                    8.64,
                    84.1,
                    13.1,
                    "Hortikultura, peternakan & sentra kerajinan masyarakat",
                ),
                (
                    "Ambarawa",
                    38460,
                    30.99,
                    8,
                    8.92,
                    85.0,
                    13.4,
                    "Pertanian padi sawah, agrowisata & pasar tradisional",
                ),
                (
                    "Pardasuka",
                    35740,
                    94.64,
                    13,
                    10.85,
                    76.8,
                    15.6,
                    "Perkebunan kakao, kopi robusta & ekowisata perbukitan",
                ),
                (
                    "Adiluwih",
                    36890,
                    74.82,
                    13,
                    9.74,
                    79.5,
                    14.8,
                    "Pertanian jagung, singkong & pengembangan pangan lokal",
                ),
                (
                    "Banyumas",
                    22940,
                    39.85,
                    11,
                    9.62,
                    80.2,
                    14.2,
                    "Perkebunan rakyat, sentra gula aren & pertanian terpadu",
                ),
                (
                    "Pagelaran Utara",
                    16820,
                    100.28,
                    10,
                    11.15,
                    74.6,
                    16.1,
                    "Konservasi hutan, perkebunan kakao & penyangga air Way Sekampung",
                ),
            ];

            for (name, pop, area, villages, pov, road, stunting, potential) in districts {
                create!(Self {
                    name,
                    population: pop,
                    area_km2: area,
                    villages_count: villages,
                    poverty_rate: pov,
                    road_good_percent: road,
                    stunting_rate: stunting,
                    featured_potential: potential,
                    data_year: 2025,
                })
                .await?;
            }
        }

        GisPoint::seed_defaults_if_empty().await?;
        Ok(())
    }
}

impl GisPoint {
    pub async fn seed_defaults_if_empty() -> laravel::Result<()> {
        let count = Self::query()
            .filter(Self::deleted_at.is_null())
            .count()
            .await?;

        if count > 0 {
            return Ok(());
        }

        let points: [(&str, &str, &str, f64, f64, &str, &str); 8] = [
            (
                "Kantor BAPPERIDA & Komplek Pemda Kabupaten Pringsewu",
                "pemerintahan",
                "Pringsewu",
                -5.3578,
                104.9746,
                "Jl. Dr. Sugiri Syarief, MPH, Komplek Perkantoran Pemda Pringsewu",
                "Pusat koordinasi perencanaan pembangunan, riset, dan inovasi daerah Kabupaten Pringsewu.",
            ),
            (
                "Bendungan Way Sekampung",
                "infrastruktur",
                "Pagelaran",
                -5.3025,
                104.9203,
                "Pekon Bumiratu, Kecamatan Pagelaran",
                "Proyek Strategis Nasional pengendali banjir, irigasi pertanian 55.373 Ha, dan potensi agrowisata.",
            ),
            (
                "Tugu Selamat Datang Pringsewu (Tugu Bambu)",
                "pariwisata",
                "Gadingrejo",
                -5.3679,
                105.0392,
                "Jl. Lintas Barat Sumatera, Kecamatan Gadingrejo",
                "Gerbang ikonik Kabupaten Pringsewu bermahkota Siger Emas Lampung.",
            ),
            (
                "Tugu Gajah Angkat Besi Pringsewu",
                "pariwisata",
                "Pringsewu",
                -5.3586,
                104.9781,
                "Kawasan Pendopo & Pusat Kota Pringsewu",
                "Monumen simbol prestasi atlet angkat besi kebanggaan Pringsewu di kancah dunia.",
            ),
            (
                "RSUD Kabupaten Pringsewu",
                "kesehatan",
                "Pringsewu",
                -5.3642,
                104.9698,
                "Jl. Lintas Barat Pekon Fajar Agung Barat, Pringsewu",
                "Rumah Sakit Umum Daerah rujukan utama layanan kesehatan masyarakat Kabupaten Pringsewu.",
            ),
            (
                "Pasar Induk & Sentra UMKM Pringsewu",
                "umkm",
                "Pringsewu",
                -5.3572,
                104.9804,
                "Jl. Jenderal Sudirman, Pringsewu Tengah",
                "Pusat aktivitas perdagangan hasil pertanian, kebutuhan pokok, dan UMKM lokal.",
            ),
            (
                "Kawasan Talang Indah Pajaresuk",
                "pariwisata",
                "Pringsewu",
                -5.3496,
                104.9562,
                "Pekon Pajaresuk, Kecamatan Pringsewu",
                "Destinasi wisata sejarah irigasi kolonial dan ruang terbuka hijau masyarakat.",
            ),
            (
                "Sentra Lumbung Pangan Gadingrejo",
                "pertanian",
                "Gadingrejo",
                -5.3685,
                105.0218,
                "Hamparan Sawah Irigasi Teknis, Kecamatan Gadingrejo",
                "Kawasan pertanian pangan berkelanjutan (LP2B) penopang ketahanan pangan daerah.",
            ),
        ];

        for (name, category, district_name, lat, lng, address, desc) in points {
            create!(Self {
                name,
                category,
                district_name,
                latitude: lat,
                longitude: lng,
                address,
                description: Some(desc.to_owned()),
                is_active: true,
            })
            .await?;
        }

        Ok(())
    }
}
