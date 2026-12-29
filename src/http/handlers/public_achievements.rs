use laravel::inertia::{self, Page, props};

use crate::models::{DevelopmentAchievement, DevelopmentTrend};

pub async fn index() -> laravel::Result<Page> {
    DevelopmentAchievement::seed_defaults_if_empty().await?;

    let indicators = DevelopmentAchievement::query()
        .filter(
            DevelopmentAchievement::deleted_at.is_null()
                & DevelopmentAchievement::is_active.eq(true),
        )
        .order_by(DevelopmentAchievement::sort_order.asc())
        .order_by(DevelopmentAchievement::created_at.asc())
        .get()
        .await?;

    let trends = DevelopmentTrend::query()
        .filter(DevelopmentTrend::deleted_at.is_null())
        .order_by(DevelopmentTrend::year.asc())
        .order_by(DevelopmentTrend::sort_order.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "Public/CapaianPembangunan",
        props! {
            indicators,
            trends,
        },
    ))
}
