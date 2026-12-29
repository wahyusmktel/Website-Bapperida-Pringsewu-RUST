use laravel::model::{create, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model]
pub struct RunningText {
    pub id: Uuid,
    pub content: String,
    pub link_url: Option<String>,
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

impl RunningText {
    pub async fn seed_defaults_if_empty() -> laravel::Result<()> {
        let count = Self::query()
            .filter(Self::deleted_at.is_null())
            .count()
            .await?;

        if count > 0 {
            return Ok(());
        }

        let defaults = [
            (
                "Selamat Datang di Portal Resmi BAPPERIDA Kabupaten Pringsewu — Maju, Mandiri, dan Berkelanjutan",
                None,
                1,
            ),
            (
                "Dokumen Perencanaan RKPD, RPJMD, & RPJPD Kabupaten Pringsewu kini dapat diunduh secara terbuka melalui menu Dokumen",
                Some("/dokumen/perencanaan"),
                2,
            ),
            (
                "Layanan Pengisian Formulir Checklist Audit Kelayakan Operasional SPPG (Satgas MBG) telah tersedia secara daring",
                Some("/audit-sppg"),
                3,
            ),
            (
                "Sampaikan saran, aspirasi, dan permohonan data pembangunan melalui kanal Layanan & Aspirasi atau SPAN-LAPOR!",
                Some("/layanan"),
                4,
            ),
        ];

        for (content, link_url, sort_order) in defaults {
            create!(RunningText {
                content,
                link_url: link_url.map(str::to_owned),
                sort_order,
                is_active: true,
            })
            .await?;
        }

        Ok(())
    }
}
