use laravel::inertia::{self, Page, props};

use crate::models::Podcast;

pub async fn index() -> laravel::Result<Page> {
    Podcast::seed_defaults_if_empty().await?;

    let episodes = Podcast::query()
        .filter(Podcast::deleted_at.is_null() & Podcast::is_active.eq(true))
        .order_by(Podcast::episode_number.desc())
        .order_by(Podcast::created_at.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "Public/SwaraBapperida",
        props! {
            episodes,
        },
    ))
}
