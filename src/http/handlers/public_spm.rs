use laravel::inertia::{self, Page, props};
use serde_json::json;

use crate::models::{NewsArticle, SpmMedia, SpmSector, SpmTrend};

pub async fn index() -> laravel::Result<Page> {
    SpmSector::seed_defaults_if_empty().await?;

    let sectors = SpmSector::query()
        .filter(SpmSector::deleted_at.is_null() & SpmSector::is_active.eq(true))
        .order_by(SpmSector::sort_order.asc())
        .order_by(SpmSector::created_at.asc())
        .get()
        .await?;

    let trends = SpmTrend::query()
        .filter(SpmTrend::deleted_at.is_null())
        .order_by(SpmTrend::year.asc())
        .get()
        .await?;

    let media = SpmMedia::query()
        .filter(SpmMedia::deleted_at.is_null() & SpmMedia::is_active.eq(true))
        .order_by(SpmMedia::sort_order.asc())
        .order_by(SpmMedia::created_at.desc())
        .get()
        .await?;

    let raw_news = NewsArticle::query()
        .filter(NewsArticle::is_published.eq(true) & NewsArticle::deleted_at.is_null())
        .order_by(NewsArticle::published_at.desc())
        .limit(4)
        .get()
        .await?;

    let spm_news: Vec<serde_json::Value> = raw_news
        .iter()
        .map(|a| {
            json!({
                "id": a.id,
                "title": a.title,
                "slug": a.slug,
                "excerpt": a.excerpt,
                "featured_image": a.featured_image,
                "published_at": a.published_at.unwrap_or(a.created_at),
            })
        })
        .collect();

    Ok(inertia::render(
        "Public/Spm",
        props! {
            sectors,
            trends,
            media,
            spmNews => spm_news,
        },
    ))
}
