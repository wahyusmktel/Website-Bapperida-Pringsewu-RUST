use laravel::inertia::{self, Page, props};

use crate::models::{GisDistrict, NationalPriority};

pub async fn index() -> laravel::Result<Page> {
    NationalPriority::seed_defaults_if_empty().await?;
    GisDistrict::seed_defaults_if_empty().await?;

    let items = NationalPriority::query()
        .filter(NationalPriority::deleted_at.is_null() & NationalPriority::is_active.eq(true))
        .order_by(NationalPriority::sort_order.asc())
        .order_by(NationalPriority::created_at.asc())
        .get()
        .await?;

    let districts = GisDistrict::query()
        .filter(GisDistrict::deleted_at.is_null())
        .order_by(GisDistrict::name.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "Public/PrioritasNasional",
        props! {
            items,
            districts,
        },
    ))
}
