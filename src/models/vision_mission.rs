use laravel::model::{create, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde_json::json;

#[model]
pub struct VisionMission {
    pub id: Uuid,
    pub period_label: String,
    pub hero_title: String,
    pub hero_subtitle: String,
    pub vision_headline: String,
    pub vision_acronym: String,
    pub vision_description: String,
    pub vision_pillars_json: String,
    pub mission_title: String,
    pub mission_period: String,
    pub mission_intro: String,
    pub missions_json: String,
    pub cta_title: String,
    pub cta_description: String,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

impl VisionMission {
    pub async fn current_or_seed() -> laravel::Result<Self> {
        if let Some(existing) = Self::query()
            .filter(Self::deleted_at.is_null())
            .order_by(Self::created_at.asc())
            .first()
            .await?
        {
            return Ok(existing);
        }

        let default_pillars = json!([
            {
                "number": "01",
                "title": "MANDIRI",
                "desc": "Mampu menggali, mengelola, dan memanfaatkan berbagai potensi sumber daya alam (SDA) dan sumber daya manusia (SDM) yang ada di wilayah Kabupaten Pringsewu secara berdikari dan berkesinambungan."
            },
            {
                "number": "02",
                "title": "AMAN",
                "desc": "Terciptanya ketenangan, kenyamanan, dan kedamaian dalam segala aspek kehidupan masyarakat Pringsewu yang dilindungi oleh kepastian hukum dan rasa aman bermasyarakat."
            },
            {
                "number": "03",
                "title": "KONDUSIF",
                "desc": "Situasi atau kondisi kehidupan masyarakat yang senantiasa tertib, stabil, tenteram, dan harmonis dalam mendukung dinamika sosial, ekonomi, serta pembangunan daerah."
            },
            {
                "number": "04",
                "title": "MAJU",
                "desc": "Bergerak ke depan menuju perkembangan yang lebih baik pada aspek kualitas pembangunan sumber daya manusia, pertumbuhan ekonomi daerah, serta kelayakan prasarana dan sarana."
            },
            {
                "number": "05",
                "title": "UNGGUL",
                "desc": "Memiliki kemampuan yang lebih baik, kompetitif, tinggi, tangguh, optimis, dan berdaya cipta kreatif dalam menghasilkan karya nyata dan prestasi daerah yang membanggakan."
            },
            {
                "number": "06",
                "title": "RELIGIUS",
                "desc": "Tatanan kehidupan masyarakat Pringsewu senantiasa menjunjung tinggi nilai, norma kesopanan, toleransi kerukunan, serta kaidah ajaran agama yang dianut sebagai pondasi moral daerah."
            }
        ]);

        let default_missions = json!([
            {
                "number": "01",
                "title": "Optimalisasi Kualitas dan Pemanfaatan Sumber Daya Manusia",
                "desc": "Meningkatkan kompetensi, taraf kesehatan prima, akses pendidikan bermutu, dan perluasan kesempatan berkarya bagi seluruh masyarakat demi melahirkan generasi Pringsewu yang unggul dan berkarakter."
            },
            {
                "number": "02",
                "title": "Meningkatkan Pertumbuhan Ekonomi Berbasis Keunggulan Daerah",
                "desc": "Mendorong akselerasi ekonomi daerah yang inklusif melalui penguatan komoditas unggulan agribisnis, pemberdayaan koperasi dan UMKM, inovasi industri kreatif, serta perluasan peluang investasi."
            },
            {
                "number": "03",
                "title": "Penyelenggaraan Tata Kelola yang Profesional, Modern, dan Inovatif",
                "desc": "Mewujudkan birokrasi pemerintahan yang bersih, transparan, akuntabel, dan adaptif berbasis pemanfaatan teknologi informasi (SPBE), riset ilmiah terapan, serta budaya pelayanan prima."
            },
            {
                "number": "04",
                "title": "Mempertahankan Swasembada Pangan yang Berwawasan Lingkungan",
                "desc": "Menjaga kemandirian dan lumbung pangan daerah melalui perlindungan lahan pertanian berkelanjutan, modernisasi sarana irigasi, serta konservasi lingkungan hidup yang ramah alam."
            },
            {
                "number": "05",
                "title": "Peningkatan Prasarana dan Sarana Pelayanan Dasar yang Berkelanjutan",
                "desc": "Mempercepat pemerataan konektivitas infrastruktur jalan dan jembatan, penyediaan air minum bersih, sanitasi layak, fasilitas publik ramah warga, dan penataan permukiman yang tangguh."
            }
        ]);

        create!(VisionMission {
            period_label: "Haluan Pembangunan Daerah Periode 2025–2029",
            hero_title: "Visi & Misi Kabupaten Pringsewu",
            hero_subtitle: "Visi dan misi daerah menunjukkan cita-cita dan tujuan masa depan untuk pembangunan oleh Bupati dan Wakil Bupati Pringsewu, serta mencerminkan aspirasi luhur seluruh masyarakat yang terlibat dalam pembangunan.",
            vision_headline: "PRINGSEWU MAKMUR",
            vision_acronym: "Mandiri, Aman, Kondusif, Maju, Unggul, Religius",
            vision_description: "Visi ini menjadi kompas arah kebijakan BAPPERIDA dalam menyusun dokumen perencanaan strategis dan mengoordinasikan seluruh sektor pembangunan di Kabupaten Pringsewu.",
            vision_pillars_json: default_pillars.to_string(),
            mission_title: "Misi Bupati dan Wakil Bupati Kabupaten Pringsewu",
            mission_period: "Periode Tahun 2025–2029",
            mission_intro: "Untuk mencapai Visi \"PRINGSEWU MAKMUR\", Bupati dan Wakil Bupati Kabupaten Pringsewu Periode Tahun 2025–2029 merumuskan 5 Misi pembangunan strategis sebagai berikut:",
            missions_json: default_missions.to_string(),
            cta_title: "Bersatu Mewujudkan Pringsewu Makmur & Sejahtera",
            cta_description: "BAPPERIDA Kabupaten Pringsewu mengajak segenap pemangku kepentingan, akademisi, periset, pelaku usaha, dan masyarakat luas untuk berkolaborasi mewujudkan cita-cita daerah yang berdaya saing, lestari, dan bermartabat.",
        })
        .await
    }
}
