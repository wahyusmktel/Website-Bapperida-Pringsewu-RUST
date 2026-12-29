use laravel::model::{create, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::NewsArticle;

#[model]
pub struct NewsComment {
    pub id: Uuid,
    pub article_id: Uuid,
    pub parent_id: Option<Uuid>,
    pub author_name: String,
    pub author_email: Option<String>,
    pub body: String,
    #[default]
    pub status: String,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

impl NewsComment {
    pub async fn seed_defaults_if_empty() -> laravel::Result<()> {
        let count = Self::query()
            .filter(Self::deleted_at.is_null())
            .count()
            .await?;

        if count > 0 {
            return Ok(());
        }

        let Some(lead) = NewsArticle::query()
            .filter(NewsArticle::deleted_at.is_null() & NewsArticle::is_published.eq(true))
            .order_by(NewsArticle::is_featured.desc())
            .order_by(NewsArticle::published_at.desc())
            .first()
            .await?
        else {
            return Ok(());
        };

        let root = create!(NewsComment {
            article_id: lead.id,
            parent_id: None::<Uuid>,
            author_name: "Ahmad Fauzi",
            author_email: Some("ahmad.fauzi@pringsewu.id".to_owned()),
            body: "Sangat mengapresiasi keterbukaan informasi Musrenbang RKPD ini. Semoga usulan prioritas infrastruktur jalan pekon dan irigasi pertanian ikut menjadi fokus utama tahun 2027.",
            status: "approved",
        })
        .await?;

        let _ = create!(NewsComment {
            article_id: lead.id,
            parent_id: Some(root.id),
            author_name: "Tim Redaksi BAPPERIDA",
            author_email: Some("bapperida@pringsewukab.go.id".to_owned()),
            body: "Terima kasih atas masukannya, Pak Ahmad. Seluruh usulan prioritas dari tingkat pekon dan kecamatan telah dihimpun melalui forum Musrenbang untuk diselaraskan dalam rancangan akhir RKPD.",
            status: "approved",
        })
        .await?;

        let _ = create!(NewsComment {
            article_id: lead.id,
            parent_id: None::<Uuid>,
            author_name: "Siti Rahmawati",
            author_email: Some("siti.rahma@example.id".to_owned()),
            body: "Apakah dokumen rancangan awal RKPD 2027 nantinya juga dapat diunduh langsung melalui menu Dokumen Perencanaan?",
            status: "pending",
        })
        .await?;

        Ok(())
    }
}
