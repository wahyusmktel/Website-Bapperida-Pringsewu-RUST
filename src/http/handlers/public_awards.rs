use laravel::inertia::{self, Page, props};

use crate::models::Award;

pub async fn index() -> laravel::Result<Page> {
    Award::seed_defaults_if_empty().await?;
    let awards = Award::query()
        .filter(Award::deleted_at.is_null() & Award::is_published.eq(true))
        .order_by(Award::year.desc())
        .order_by(Award::sort_order.asc())
        .order_by(Award::created_at.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "Public/Penghargaan",
        props! {
            awards,
        },
    ))
}
