use laravel::model::{create, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model(table = "national_priorities")]
pub struct NationalPriority {
    pub id: Uuid,
    pub code: String,
    pub title: String,
    pub description: String,
    #[default]
    pub realization_percent: i32,
    #[default]
    pub target_percent: i32,
    #[default]
    pub status_indicator: String,
    #[default]
    pub icon_key: String,
    #[default]
    pub period_label: String,
    pub regional_alignment: Option<String>,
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

impl NationalPriority {
    pub async fn seed_defaults_if_empty() -> laravel::Result<()> {
        let count = Self::query()
            .filter(Self::deleted_at.is_null())
            .count()
            .await?;

        if count > 0 {
            return Ok(());
        }

        // 9 Prioritas Pembangunan Nasional (PPN) yang diselaraskan di Kabupaten Pringsewu
        let samples: [(&str, &str, &str, i32, i32, &str, &str, &str, i32); 9] = [
            (
                "PN-01",
                "Meneguhkan Ketahanan Ekonomi",
                "Penguatan ketahanan pangan daerah, hilirisasi pertanian beras & kakao, stabilisasi harga pokok, serta pemberdayaan UMKM produktif di Kabupaten Pringsewu.",
                89,
                90,
                "positive",
                "chart",
                "Selaras dengan Bidang PSDA & Program Prioritas UMKM/Petani",
                1,
            ),
            (
                "PN-02",
                "Mengembangkan Wilayah & Pemerataan",
                "Pengurangan kesenjangan antar kecamatan melalui pengembangan kawasan strategis Bendungan Way Sekampung dan konektivitas sentra produksi pekon.",
                87,
                99,
                "stagnant",
                "map",
                "Selaras dengan Bidang IPW & Penataan RTRW Kabupaten Pringsewu",
                2,
            ),
            (
                "PN-03",
                "Meningkatkan SDM Berkualitas & Berdaya Saing",
                "Percepatan penurunan stunting, penguatan layanan kesehatan primer, peningkatan mutu pendidikan dasar, serta pelatihan vokasi generasi muda.",
                93,
                99,
                "positive",
                "users",
                "Selaras dengan Bidang PPM & Aksi Konvergensi Stunting TPPS",
                3,
            ),
            (
                "PN-04",
                "Revolusi Mental & Pembangunan Kebudayaan",
                "Pelestarian warisan budaya lokal Lampung, penguatan wastra Tapis Pringsewu, literasi masyarakat, serta penguatan karakter gotong royong pekon.",
                85,
                87,
                "positive",
                "heart",
                "Selaras dengan Bidang PPM & Pelestarian Kearifan Lokal",
                4,
            ),
            (
                "PN-05",
                "Memperkuat Infrastruktur Dasar & Layanan",
                "Pembangunan jalan mantap, jembatan penghubung antar wilayah, irigasi teknis pertanian, penyediaan air minum layak, dan sanitasi masyarakat.",
                87,
                90,
                "positive",
                "road",
                "Selaras dengan Bidang IPW & Program Jalan Mantap Pringsewu",
                5,
            ),
            (
                "PN-06",
                "Membangun Lingkungan Hidup & Ketahanan Bencana",
                "Peningkatan Indeks Kualitas Lingkungan Hidup (IKLH), konservasi daerah aliran sungai Way Sekampung, ruang terbuka hijau, dan pengelolaan persampahan.",
                79,
                95,
                "stagnant",
                "leaf",
                "Selaras dengan Bidang IPW & PSDA (Konservasi Lingkungan)",
                6,
            ),
            (
                "PN-07",
                "Stabilitas Wilayah & Pelayanan Publik Prima",
                "Penguatan ketertiban umum, kemudahan akses layanan publik terpadu (MPP), serta kanal pengaduan masyarakat yang responsif dan transparan.",
                92,
                99,
                "positive",
                "shield",
                "Selaras dengan Sekretariat & Integrasi SPAN-LAPOR! / PPID",
                7,
            ),
            (
                "PN-08",
                "Reformasi Birokrasi & Digitalisasi SPBE",
                "Transformasi digital pemerintahan, interoperabilitas Satu Data Pringsewu, serta peningkatan akuntabilitas kinerja instansi (SAKIP Predikat A).",
                92,
                95,
                "positive",
                "scale",
                "Selaras dengan Bidang PPE & Ekosistem Satu Data Pringsewu",
                8,
            ),
            (
                "PN-09",
                "Tata Kelola Pemerintahan & Inovasi Daerah",
                "Penguatan tata kelola perencanaan berbasis bukti (evidence-based planning), riset terapan daerah, dan akselerasi Indeks Inovasi Daerah (IID).",
                94,
                99,
                "positive",
                "landmark",
                "Selaras dengan Bidang RIDA & Kompetisi Inovasi Daerah (KID)",
                9,
            ),
        ];

        for (code, title, desc, real_pct, target_pct, status, icon_key, alignment, sort_order) in samples {
            create!(Self {
                code,
                title,
                description: desc,
                realization_percent: real_pct,
                target_percent: target_pct,
                status_indicator: status,
                icon_key,
                period_label: "RPJMN 2025–2029",
                regional_alignment: Some(alignment.to_owned()),
                sort_order,
                is_active: true,
            })
            .await?;
        }

        Ok(())
    }
}
