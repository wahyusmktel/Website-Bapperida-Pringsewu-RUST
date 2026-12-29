use laravel::model::{create, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model(table = "podcasts")]
pub struct Podcast {
    pub id: Uuid,
    #[default]
    pub media_type: String,
    #[default]
    pub episode_number: i32,
    pub title: String,
    #[default]
    pub host_or_guest: String,
    #[default]
    pub category: String,
    #[default]
    pub duration_label: String,
    pub description: String,
    pub cover_image: Option<String>,
    pub audio_path: Option<String>,
    pub youtube_url: Option<String>,
    #[default]
    pub published_date: String,
    #[default]
    pub play_count: i32,
    #[default]
    pub is_featured: bool,
    #[default]
    pub is_active: bool,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

impl Podcast {
    pub async fn seed_defaults_if_empty() -> laravel::Result<()> {
        let count = Self::query()
            .filter(Self::deleted_at.is_null())
            .count()
            .await?;

        if count > 0 {
            return Ok(());
        }

        // 4 Audio Podcast + 3 Video Podcast sampel SWARA BAPPERIDA Kabupaten Pringsewu
        let episodes: [(&str, i32, &str, &str, &str, &str, &str, Option<&str>, Option<&str>, Option<&str>, &str, i32, bool); 7] = [
            (
                "audio",
                1,
                "Arah Pembangunan Kabupaten Pringsewu 2026: Dari Musrenbang Pekon ke RKPD",
                "Host: Tim Swara BAPPERIDA • Narasumber: Kepala BAPPERIDA Pringsewu",
                "Perencanaan",
                "18:45",
                "Obrolan santai tapi mendalam mengenai bagaimana usulan warga dari tingkat pekon dan kecamatan dikawal menjadi program prioritas RKPD Kabupaten Pringsewu.",
                Some("/images/hero/hero_welcome_arch.jpg"),
                Some("/audio/swara_sample.wav"),
                None,
                "2026-03-18",
                428,
                true,
            ),
            (
                "audio",
                2,
                "Bendungan Way Sekampung & Masa Depan Lumbung Pangan serta Agrowisata Pringsewu",
                "Host: Swara Studio • Narasumber: Bidang IPW & PSDA BAPPERIDA",
                "Infrastruktur",
                "22:10",
                "Mengupas manfaat strategis irigasi teknis Way Sekampung bagi petani Gadingrejo–Pagelaran serta pengembangan kawasan agrowisata berkelanjutan.",
                Some("/images/hero/hero_way_sekampung.jpg"),
                Some("/audio/swara_sample.wav"),
                None,
                "2026-03-10",
                365,
                false,
            ),
            (
                "audio",
                3,
                "Pringsewu Innovation Award: Mendorong Inovasi Warga, Pelajar, dan UMKM Naik Kelas",
                "Host: Swara Studio • Narasumber: Bidang RIDA BAPPERIDA Pringsewu",
                "Inovasi Daerah",
                "16:30",
                "Tips dan cerita inspiratif para inovator lokal Kabupaten Pringsewu dalam melahirkan solusi pelayanan publik dan produk kreatif bernilai tambah.",
                Some("/images/hero/hero_tugu_gajah.jpg"),
                Some("/audio/swara_sample.wav"),
                None,
                "2026-02-26",
                312,
                false,
            ),
            (
                "audio",
                4,
                "Konvergensi 8 Aksi Penurunan Stunting & Pemanfaatan Pangan Lokal Ikan Air Tawar",
                "Host: Swara Studio • Narasumber: TPPS & Bidang PPM BAPPERIDA",
                "Stunting & SDM",
                "19:55",
                "Bagaimana kolaborasi Posyandu, Kader Pembangunan Manusia (KPM), dan sentra perikanan air tawar Pagelaran menekan prevalensi stunting di Pringsewu.",
                Some("/images/hero/hero_way_sekampung.jpg"),
                Some("/audio/swara_sample.wav"),
                None,
                "2026-02-14",
                289,
                false,
            ),
            (
                "video",
                5,
                "SWARA BAPPERIDA Video Podcast: Transformasi Digital Perencanaan & Satu Data Pringsewu",
                "Studio Swara BAPPERIDA Kabupaten Pringsewu",
                "Perencanaan",
                "25:12",
                "Bincang visual mengenai integrasi WebGIS 9 kecamatan, Satu Data Pringsewu, dan keterbukaan informasi pembangunan untuk masyarakat.",
                Some("/images/hero/hero_welcome_arch.jpg"),
                None,
                Some("https://www.youtube.com/watch?v=aqz-KE-bpKQ"),
                "2026-03-14",
                640,
                true,
            ),
            (
                "video",
                6,
                "Potensi Unggulan 11.215+ UMKM & Wastra Tapis Lampung Kabupaten Pringsewu",
                "Studio Swara BAPPERIDA × Pelaku UMKM Lokal",
                "Ekonomi & UMKM",
                "21:05",
                "Menyelami kisah pengrajin Tapis Lampung, olahan kopi, dan makanan ringan khas Pringsewu dalam menembus pasar digital nasional.",
                Some("/images/hero/hero_tugu_gajah.jpg"),
                None,
                Some("https://www.youtube.com/watch?v=ScMzIvxBSi4"),
                "2026-02-28",
                515,
                false,
            ),
            (
                "video",
                7,
                "Menjaga Ketahanan Pangan & Irigasi Modern di Kawasan Strategis Way Sekampung",
                "Studio Swara BAPPERIDA Kabupaten Pringsewu",
                "Infrastruktur",
                "17:40",
                "Liputan khusus dan dialog lapangan bersama petani serta perencana wilayah mengenai optimalisasi kawasan Bendungan Way Sekampung.",
                Some("/images/hero/hero_way_sekampung.jpg"),
                None,
                Some("https://www.youtube.com/watch?v=aqz-KE-bpKQ"),
                "2026-02-09",
                470,
                false,
            ),
        ];

        for (mtype, ep, title, host, cat, dur, desc, cover, audio, yt, pdate, plays, feat) in episodes {
            create!(Self {
                media_type: mtype,
                episode_number: ep,
                title,
                host_or_guest: host,
                category: cat,
                duration_label: dur,
                description: desc,
                cover_image: cover.map(|s| s.to_owned()),
                audio_path: audio.map(|s| s.to_owned()),
                youtube_url: yt.map(|s| s.to_owned()),
                published_date: pdate,
                play_count: plays,
                is_featured: feat,
                is_active: true,
            })
            .await?;
        }

        Ok(())
    }
}
