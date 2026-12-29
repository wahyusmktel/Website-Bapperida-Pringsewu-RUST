use laravel::inertia::{self, Page, props};

use crate::models::{SdgsGoal, SdgsPartnership, SiteSetting};

pub async fn index() -> laravel::Result<Page> {
    SdgsGoal::seed_defaults_if_empty().await?;
    SdgsPartnership::seed_defaults_if_empty().await?;
    let settings = SiteSetting::current_or_seed().await?;

    let goals = SdgsGoal::query()
        .filter(SdgsGoal::deleted_at.is_null() & SdgsGoal::is_active.eq(true))
        .order_by(SdgsGoal::goal_number.asc())
        .get()
        .await?;

    let partnerships = SdgsPartnership::query()
        .filter(SdgsPartnership::deleted_at.is_null() & SdgsPartnership::is_active.eq(true))
        .order_by(SdgsPartnership::sort_order.asc())
        .order_by(SdgsPartnership::created_at.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "Public/SdgsDaerah",
        props! {
            goals,
            partnerships,
            showSdgsCollaboration => settings.show_sdgs_collaboration,
        },
    ))
}
