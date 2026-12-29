use laravel::inertia::{self, Page, props};
use serde_json::json;

use crate::models::{GisDistrict, NewsArticle, NewsCategory, PovertyProgram, PovertyTrend};

pub async fn index() -> laravel::Result<Page> {
    PovertyTrend::seed_defaults_if_empty().await?;
    GisDistrict::seed_defaults_if_empty().await?;

    let trends = PovertyTrend::query()
        .filter(PovertyTrend::deleted_at.is_null())
        .order_by(PovertyTrend::year.asc())
        .get()
        .await?;

    let programs = PovertyProgram::query()
        .filter(PovertyProgram::deleted_at.is_null() & PovertyProgram::is_active.eq(true))
        .order_by(PovertyProgram::sort_order.asc())
        .order_by(PovertyProgram::created_at.asc())
        .get()
        .await?;

    // Sinkronisasi langsung dengan data spasial 9 Kecamatan dari WebGIS (poverty_rate)
    let districts = GisDistrict::query()
        .filter(GisDistrict::deleted_at.is_null())
        .order_by(GisDistrict::poverty_rate.desc())
        .get()
        .await?;

    let ppm_cat = NewsCategory::query()
        .filter(NewsCategory::slug.eq("ppm") & NewsCategory::deleted_at.is_null())
        .first()
        .await?;

    let raw_news = if let Some(cat) = ppm_cat {
        NewsArticle::query()
            .filter(
                NewsArticle::category_id.eq(cat.id)
                    & NewsArticle::is_published.eq(true)
                    & NewsArticle::deleted_at.is_null(),
            )
            .order_by(NewsArticle::published_at.desc())
            .limit(4)
            .get()
            .await?
    } else {
        NewsArticle::query()
            .filter(NewsArticle::is_published.eq(true) & NewsArticle::deleted_at.is_null())
            .order_by(NewsArticle::published_at.desc())
            .limit(4)
            .get()
            .await?
    };

    let poverty_news: Vec<serde_json::Value> = raw_news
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
        "Public/Kemiskinan",
        props! {
            trends,
            programs,
            districts,
            povertyNews => poverty_news,
        },
    ))
}
