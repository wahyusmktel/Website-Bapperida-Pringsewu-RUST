use laravel::inertia::{self, Page, props};

use crate::models::RegionalPriority;

pub async fn index() -> laravel::Result<Page> {
    RegionalPriority::seed_defaults_if_empty().await?;

    let items = RegionalPriority::query()
        .filter(RegionalPriority::deleted_at.is_null() & RegionalPriority::is_active.eq(true))
        .order_by(RegionalPriority::sort_order.asc())
        .order_by(RegionalPriority::created_at.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "Public/PrioritasDaerah",
        props! {
            items,
        },
    ))
}
