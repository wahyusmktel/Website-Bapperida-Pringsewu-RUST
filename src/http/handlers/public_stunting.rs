use laravel::inertia::{self, Page, props};
use serde_json::json;

use crate::models::{GisDistrict, NewsArticle, NewsCategory, StuntingAction, StuntingTrend};

pub async fn index() -> laravel::Result<Page> {
    StuntingTrend::seed_defaults_if_empty().await?;
    GisDistrict::seed_defaults_if_empty().await?;

    let trends = StuntingTrend::query()
        .filter(StuntingTrend::deleted_at.is_null())
        .order_by(StuntingTrend::year.asc())
        .get()
        .await?;

    let actions = StuntingAction::query()
        .filter(StuntingAction::deleted_at.is_null() & StuntingAction::is_active.eq(true))
        .order_by(StuntingAction::step_number.asc())
        .order_by(StuntingAction::created_at.asc())
        .get()
        .await?;

    // Sinkronisasi langsung dengan data spasial 9 Kecamatan dari WebGIS (stunting_rate)
    let districts = GisDistrict::query()
        .filter(GisDistrict::deleted_at.is_null())
        .order_by(GisDistrict::stunting_rate.desc())
        .get()
        .await?;

    // Ambil berita terbaru dari Bidang PPM (Pemerintahan & Pembangunan Manusia / Stunting)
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

    let stunting_news: Vec<serde_json::Value> = raw_news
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
        "Public/Stunting",
        props! {
            trends,
            actions,
            districts,
            stuntingNews => stunting_news,
        },
    ))
}
