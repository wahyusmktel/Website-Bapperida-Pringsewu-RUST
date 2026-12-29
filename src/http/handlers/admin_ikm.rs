use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::public_ikm::compute_summary;
use crate::models::{ActivityLog, IkmResponse, User};

pub async fn index(_user: Authenticated<User>) -> laravel::Result<Page> {
    IkmResponse::seed_defaults_if_empty().await?;

    let responses = IkmResponse::query()
        .filter(IkmResponse::deleted_at.is_null())
        .order_by(IkmResponse::created_at.desc())
        .get()
        .await?;

    let verified: Vec<IkmResponse> = responses
        .iter()
        .filter(|r| r.is_verified)
        .cloned()
        .collect();
    let summary = compute_summary(&verified);

    Ok(inertia::render(
        "Admin/Ikm/Index",
        props! {
            responses,
            summary,
        },
    ))
}

pub async fn toggle_verify(
    Authenticated(user): Authenticated<User>,
    mut ikm_response: IkmResponse,
    request: Request,
) -> laravel::Result<Redirect> {
    if ikm_response.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let next_val = !ikm_response.is_verified;
    let rid = ikm_response.id;
    let name = ikm_response.respondent_name.clone();

    update!(ikm_response {
        is_verified: next_val,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "ikm.toggled",
        format!(
            "{} hasil survei IKM dari \"{name}\".",
            if next_val { "Memverifikasi" } else { "Menyembunyikan" }
        ),
        Some(json!({ "id": rid, "is_verified": next_val })),
    )
    .await;

    Ok(redirect!(index).with("status", "Status verifikasi responden IKM diperbarui."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut ikm_response: IkmResponse,
    request: Request,
) -> laravel::Result<Redirect> {
    if ikm_response.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let rid = ikm_response.id;
    let name = ikm_response.respondent_name.clone();

    update!(ikm_response {
        is_verified: false,
        deleted_at: Some(laravel::now()),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "ikm.deleted",
        format!("Menghapus (soft-delete) responden IKM: \"{name}\"."),
        Some(json!({ "id": rid })),
    )
    .await;

    Ok(redirect!(index).with("status", "Data responden IKM berhasil dihapus."))
}

async fn record_log(
    request: &Request,
    user: &User,
    action: &str,
    description: String,
    properties: Option<serde_json::Value>,
) {
    let ip = Some(request.ip().to_string());
    let user_agent = request.header("user-agent").map(|ua| {
        let s = ua.to_owned();
        if s.len() > 500 { s[..500].to_owned() } else { s }
    });

    ActivityLog::record(action, description, Some(user.id), ip, user_agent, properties).await;
}
