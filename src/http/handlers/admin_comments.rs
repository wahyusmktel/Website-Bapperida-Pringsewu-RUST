use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::json;

use crate::models::{ActivityLog, NewsArticle, NewsComment, User};

pub async fn index(_user: Authenticated<User>) -> laravel::Result<Page> {
    NewsComment::seed_defaults_if_empty().await?;

    let articles = NewsArticle::query()
        .filter(NewsArticle::deleted_at.is_null())
        .get()
        .await?;
    let article_map: HashMap<Uuid, &NewsArticle> = articles.iter().map(|a| (a.id, a)).collect();

    let raw_comments = NewsComment::query()
        .filter(NewsComment::deleted_at.is_null())
        .order_by(NewsComment::created_at.desc())
        .get()
        .await?;

    let comments: Vec<serde_json::Value> = raw_comments
        .iter()
        .map(|c| {
            let art = article_map.get(&c.article_id);
            json!({
                "id": c.id,
                "article_id": c.article_id,
                "article_title": art.map(|a| a.title.as_str()).unwrap_or("Berita tidak ditemukan"),
                "article_slug": art.map(|a| a.slug.as_str()).unwrap_or(""),
                "parent_id": c.parent_id,
                "author_name": c.author_name,
                "author_email": c.author_email,
                "body": c.body,
                "status": c.status,
                "ip_address": c.ip_address,
                "created_at": c.created_at,
            })
        })
        .collect();

    Ok(inertia::render(
        "Admin/News/Comments",
        props! { comments },
    ))
}

pub async fn approve(
    Authenticated(user): Authenticated<User>,
    mut news_comment: NewsComment,
    request: Request,
) -> laravel::Result<Redirect> {
    if news_comment.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let cid = news_comment.id;
    let author = news_comment.author_name.clone();

    update!(news_comment {
        status: "approved",
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "comment.approved",
        format!("Menyetujui komentar dari \"{author}\"."),
        Some(json!({ "id": cid })),
    )
    .await;

    Ok(redirect!(index).with("status", "Komentar disetujui dan tampil di halaman berita."))
}

pub async fn reject(
    Authenticated(user): Authenticated<User>,
    mut news_comment: NewsComment,
    request: Request,
) -> laravel::Result<Redirect> {
    if news_comment.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let cid = news_comment.id;
    let author = news_comment.author_name.clone();

    update!(news_comment {
        status: "rejected",
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "comment.rejected",
        format!("Menolak komentar dari \"{author}\"."),
        Some(json!({ "id": cid })),
    )
    .await;

    Ok(redirect!(index).with("status", "Komentar ditolak dan disembunyikan dari publik."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut news_comment: NewsComment,
    request: Request,
) -> laravel::Result<Redirect> {
    if news_comment.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let cid = news_comment.id;
    let author = news_comment.author_name.clone();

    update!(news_comment {
        status: "rejected",
        deleted_at: Some(laravel::now()),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "comment.deleted",
        format!("Menghapus (soft-delete) komentar dari \"{author}\"."),
        Some(json!({ "id": cid })),
    )
    .await;

    Ok(redirect!(index).with("status", "Komentar berhasil dihapus."))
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
