use laravel::model::{create, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model]
pub struct NewsCategory {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    #[default]
    pub sort_order: i32,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

impl NewsCategory {
    pub async fn seed_defaults_if_empty() -> laravel::Result<Vec<Self>> {
        let existing = Self::query()
            .filter(Self::deleted_at.is_null())
            .order_by(Self::sort_order.asc())
            .get()
            .await?;

        if !existing.is_empty() {
            return Ok(existing);
        }

        let defaults = [
            (
                "UMUM",
                "Sekretariat / Umum",
                "umum",
                "Kesekretariatan, tata usaha, kepegawaian, dan koordinasi internal BAPPERIDA",
                1,
            ),
            (
                "PPE",
                "Perencanaan Pengendalian dan Evaluasi",
                "ppe",
                "Penyusunan RPJPD, RPJMD, RKPD serta pengendalian dan evaluasi pembangunan daerah",
                2,
            ),
            (
                "PPM",
                "Pemerintahan dan Pembangunan Manusia",
                "ppm",
                "Bidang pendidikan, kesehatan, penurunan stunting, kemiskinan, dan tata kelola pemerintahan",
                3,
            ),
            (
                "PSDA",
                "Perekonomian dan Sumber Daya Alam",
                "psda",
                "Ketahanan pangan, hilirisasi pertanian, UMKM, pariwisata, dan ekonomi kerakyatan",
                4,
            ),
            (
                "IPW",
                "Infrastruktur dan Pengembangan Wilayah",
                "ipw",
                "Tata ruang RTRW, konektivitas jalan, sanitasi, air bersih, dan kawasan strategis",
                5,
            ),
            (
                "RIDA",
                "Riset dan Inovasi Daerah",
                "rida",
                "Penguatan ekosistem riset terapan, Indeks Inovasi Daerah (IID), dan kompetisi inovasi",
                6,
            ),
        ];

        let mut created = Vec::with_capacity(defaults.len());
        for (code, name, slug, desc, sort_order) in defaults {
            let cat = create!(NewsCategory {
                code,
                name,
                slug,
                description: Some(desc.to_owned()),
                sort_order,
            })
            .await?;
            created.push(cat);
        }

        Ok(created)
    }
}
