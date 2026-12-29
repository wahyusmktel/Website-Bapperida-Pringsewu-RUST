use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::{ValidRequest, invalid};
use serde::Deserialize;
use serde_json::json;

use crate::models::{ActivityLog, NewsArticle, NewsCategory, NewsComment};
use crate::services::captcha::{self, VerifyResult};
use crate::services::security;

const COMMENT_CAPTCHA_KEY: &str = "bapperida_comment_captcha_v1";

#[derive(Deserialize)]
pub struct SlugParam {
    pub slug: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct CommentInput {
    #[validate(required, min_length(2), max_length(120))]
    pub author_name: String,
    #[serde(default)]
    pub author_email: Option<String>,
    #[validate(required, min_length(5), max_length(2000))]
    pub body: String,
    #[serde(default)]
    pub parent_id: Option<Uuid>,
    #[validate(required, min_length(6), max_length(6))]
    pub captcha_code: String,
    #[validate(required, min_length(32), max_length(32))]
    pub captcha_token: String,
    #[serde(default)]
    pub website_url: Option<String>,
}

pub async fn index() -> laravel::Result<Page> {
    render_news_list(None).await
}

pub async fn category(Params(params): Params<SlugParam>) -> laravel::Result<Page> {
    render_news_list(Some(&params.slug)).await
}

async fn render_news_list(category_slug: Option<&str>) -> laravel::Result<Page> {
    NewsArticle::seed_defaults_if_empty().await?;

    let categories = NewsCategory::query()
        .filter(NewsCategory::deleted_at.is_null())
        .order_by(NewsCategory::sort_order.asc())
        .get()
        .await?;

    let cat_map: HashMap<Uuid, &NewsCategory> = categories.iter().map(|c| (c.id, c)).collect();

    let active_category = match category_slug {
        Some(slug) => {
            let found = categories.iter().find(|c| c.slug == slug);
            if found.is_none() {
                laravel::abort!(404);
            }
            found
        }
        None => None,
    };

    let all_published = NewsArticle::query()
        .filter(NewsArticle::deleted_at.is_null() & NewsArticle::is_published.eq(true))
        .order_by(NewsArticle::is_featured.desc())
        .order_by(NewsArticle::published_at.desc())
        .order_by(NewsArticle::created_at.desc())
        .get()
        .await?;

    let mut counts_by_cat: HashMap<Uuid, usize> = HashMap::new();
    for art in &all_published {
        *counts_by_cat.entry(art.category_id).or_insert(0) += 1;
    }

    let categories_json: Vec<serde_json::Value> = categories
        .iter()
        .map(|c| {
            json!({
                "id": c.id,
                "name": c.name,
                "code": c.code,
                "slug": c.slug,
                "description": c.description,
                "articles_count": counts_by_cat.get(&c.id).copied().unwrap_or(0),
            })
        })
        .collect();

    let articles: Vec<serde_json::Value> = all_published
        .iter()
        .filter(|a| match active_category {
            Some(cat) => a.category_id == cat.id,
            None => true,
        })
        .map(|a| {
            let cat = cat_map.get(&a.category_id);
            let ts = a.published_at.unwrap_or(a.created_at);
            json!({
                "id": a.id,
                "title": a.title,
                "slug": a.slug,
                "excerpt": a.excerpt,
                "featured_image": a.featured_image,
                "published_at": ts,
                "views_count": a.views_count,
                "is_featured": a.is_featured,
                "category_name": cat.map(|c| c.name.as_str()).unwrap_or("Umum"),
                "category_code": cat.map(|c| c.code.as_str()).unwrap_or("UMUM"),
                "category_slug": cat.map(|c| c.slug.as_str()).unwrap_or("umum"),
            })
        })
        .collect();

    let mut trending_sorted = all_published.clone();
    trending_sorted.sort_by(|a, b| b.views_count.cmp(&a.views_count));
    let trending_news: Vec<serde_json::Value> = trending_sorted
        .iter()
        .take(5)
        .map(|a| {
            let cat = cat_map.get(&a.category_id);
            let ts = a.published_at.unwrap_or(a.created_at);
            json!({
                "id": a.id,
                "title": a.title,
                "slug": a.slug,
                "featured_image": a.featured_image,
                "published_at": ts,
                "views_count": a.views_count,
                "category_code": cat.map(|c| c.code.as_str()).unwrap_or("UMUM"),
                "category_slug": cat.map(|c| c.slug.as_str()).unwrap_or("umum"),
            })
        })
        .collect();

    let active_cat_json = active_category.map(|c| {
        json!({
            "id": c.id,
            "name": c.name,
            "code": c.code,
            "slug": c.slug,
            "description": c.description,
            "articles_count": counts_by_cat.get(&c.id).copied().unwrap_or(0),
        })
    });

    Ok(inertia::render(
        "Public/News/Index",
        props! {
            activeCategory => active_cat_json,
            categories => categories_json,
            articles,
            trendingNews => trending_news,
            totalAllCount => all_published.len(),
        },
    ))
}

pub async fn show(
    Params(params): Params<SlugParam>,
    session: Session,
    request: Request,
) -> laravel::Result<Page> {
    // Jika slug adalah kategori bidang (umum, ppe, ppm, psda, ipw, rida), tampilkan daftar berita bidang tersebut
    let matched_category = NewsCategory::query()
        .filter(NewsCategory::slug.eq(&params.slug) & NewsCategory::deleted_at.is_null())
        .first()
        .await?;
    if matched_category.is_some() {
        return render_news_list(Some(&params.slug)).await;
    }

    let Some(mut article) = NewsArticle::query()
        .filter(
            NewsArticle::slug.eq(&params.slug)
                & NewsArticle::deleted_at.is_null()
                & NewsArticle::is_published.eq(true),
        )
        .first()
        .await?
    else {
        laravel::abort!(404);
    };

    // Increment view counter quietly
    let next_views = article.views_count + 1;
    let _ = update!(article {
        views_count: next_views,
    })
    .await;

    let categories = NewsCategory::query()
        .filter(NewsCategory::deleted_at.is_null())
        .order_by(NewsCategory::sort_order.asc())
        .get()
        .await?;
    let cat_map: HashMap<Uuid, &NewsCategory> = categories.iter().map(|c| (c.id, c)).collect();
    let current_cat = cat_map.get(&article.category_id);

    // Related news (same bidang, excluding current article)
    let raw_related = NewsArticle::query()
        .filter(
            NewsArticle::category_id.eq(article.category_id)
                & NewsArticle::id.ne(article.id)
                & NewsArticle::deleted_at.is_null()
                & NewsArticle::is_published.eq(true),
        )
        .order_by(NewsArticle::published_at.desc())
        .limit(4)
        .get()
        .await?;

    // Trending news (top 5 by views_count across all bidang)
    let raw_trending = NewsArticle::query()
        .filter(NewsArticle::deleted_at.is_null() & NewsArticle::is_published.eq(true))
        .order_by(NewsArticle::views_count.desc())
        .order_by(NewsArticle::published_at.desc())
        .limit(5)
        .get()
        .await?;

    // Approved comments for treeview rendering
    let approved_comments = NewsComment::query()
        .filter(
            NewsComment::article_id.eq(article.id)
                & NewsComment::status.eq("approved")
                & NewsComment::deleted_at.is_null(),
        )
        .order_by(NewsComment::created_at.asc())
        .get()
        .await?;

    let map_summary = |a: &NewsArticle| {
        let cat = cat_map.get(&a.category_id);
        json!({
            "id": a.id,
            "title": a.title,
            "slug": a.slug,
            "excerpt": a.excerpt,
            "featured_image": a.featured_image,
            "category_code": cat.map(|c| c.code.as_str()).unwrap_or("UMUM"),
            "category_name": cat.map(|c| c.name.as_str()).unwrap_or("Umum"),
            "category_slug": cat.map(|c| c.slug.as_str()).unwrap_or("umum"),
            "published_at": a.published_at.unwrap_or(a.created_at),
            "views_count": a.views_count,
        })
    };

    let related_news: Vec<serde_json::Value> = raw_related.iter().map(map_summary).collect();
    let trending_news: Vec<serde_json::Value> = raw_trending.iter().map(map_summary).collect();

    let comments: Vec<serde_json::Value> = approved_comments
        .iter()
        .map(|c| {
            json!({
                "id": c.id,
                "parent_id": c.parent_id,
                "author_name": c.author_name,
                "body": c.body,
                "created_at": c.created_at,
            })
        })
        .collect();

    let article_payload = json!({
        "id": article.id,
        "title": article.title,
        "slug": article.slug,
        "excerpt": article.excerpt,
        "content": article.content,
        "featured_image": article.featured_image,
        "meta_description": article.meta_description.clone().unwrap_or_else(|| article.excerpt.clone()),
        "views_count": next_views,
        "allow_comments": article.allow_comments,
        "published_at": article.published_at.unwrap_or(article.created_at),
        "updated_at": article.updated_at,
        "category_code": current_cat.map(|c| c.code.as_str()).unwrap_or("UMUM"),
        "category_name": current_cat.map(|c| c.name.as_str()).unwrap_or("Umum"),
        "category_slug": current_cat.map(|c| c.slug.as_str()).unwrap_or("umum"),
    });

    let ip = request.ip().to_string();
    let comment_captcha = captcha::generate_for(&session, COMMENT_CAPTCHA_KEY, &ip);

    let scheme = request
        .header("x-forwarded-proto")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("https");
    let host = request
        .header("host")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("bapperida.pringsewukab.go.id");
    let origin = if host.starts_with("127.0.0.1") || host.starts_with("localhost") {
        format!("http://{host}")
    } else {
        format!("{scheme}://{host}")
    };
    let canonical_url = format!("{origin}/berita/{}", article.slug);
    let raw_img = article
        .featured_image
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("/images/hero/hero_welcome_arch.jpg");
    let og_image = if raw_img.starts_with("http://") || raw_img.starts_with("https://") {
        raw_img.to_owned()
    } else {
        format!("{origin}{raw_img}")
    };
    let og_desc = article
        .meta_description
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| article.excerpt.clone());

    let seo_meta = json!({
        "title": format!("{} - BAPPERIDA Kabupaten Pringsewu", article.title),
        "description": og_desc,
        "image": og_image,
        "url": canonical_url,
        "type": "article",
    });

    Ok(inertia::render(
        "Public/News/Show",
        props! {
            article => article_payload,
            seoMeta => seo_meta,
            relatedNews => related_news,
            trendingNews => trending_news,
            comments,
            captcha => comment_captcha,
        },
    ))
}

pub async fn refresh_comment_captcha(
    session: Session,
    request: Request,
) -> Json<captcha::CaptchaPayload> {
    let ip = request.ip().to_string();

    Json(captcha::generate_for(&session, COMMENT_CAPTCHA_KEY, &ip))
}

pub async fn store_comment(
    Params(params): Params<SlugParam>,
    session: Session,
    req: ValidRequest<CommentInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();
    let ip = request.ip().to_string();
    let user_agent = request.header("user-agent").map(|ua| {
        let s = ua.to_owned();
        if s.len() > 500 { s[..500].to_owned() } else { s }
    });

    let Some(article) = NewsArticle::query()
        .filter(
            NewsArticle::slug.eq(&params.slug)
                & NewsArticle::deleted_at.is_null()
                & NewsArticle::is_published.eq(true),
        )
        .first()
        .await?
    else {
        laravel::abort!(404);
    };

    if !article.allow_comments {
        invalid!(body => "Komentar dinonaktifkan untuk artikel ini.");
    }

    // Layer 1: Anti-bot honeypot
    if form.website_url.as_deref().is_some_and(|v| !v.trim().is_empty()) {
        ActivityLog::record(
            "comment.bot_honeypot",
            format!("Aktivitas bot komentar terdeteksi pada artikel \"{}\" dari IP {ip}.", article.slug),
            None,
            Some(ip),
            user_agent,
            None,
        )
        .await;

        invalid!(body => "Permintaan tidak valid.");
    }

    // Layer 2: Cryptographic single-use CAPTCHA
    if let VerifyResult::Invalid(reason) = captcha::verify_for(
        &session,
        COMMENT_CAPTCHA_KEY,
        &ip,
        &form.captcha_code,
        &form.captcha_token,
    ) {
        invalid!(captcha_code => reason);
    }

    // Layer 3: Validate parent comment belongs to same article
    if let Some(pid) = form.parent_id {
        let parent = NewsComment::query()
            .filter(
                NewsComment::id.eq(pid)
                    & NewsComment::article_id.eq(article.id)
                    & NewsComment::status.eq("approved")
                    & NewsComment::deleted_at.is_null(),
            )
            .first()
            .await?;

        if parent.is_none() {
            invalid!(body => "Komentar induk yang dibalas tidak ditemukan.");
        }
    }

    // Layer 4: Active WAF Payload Inspection (XSS / Script / SQLi / SSTI Blocking)
    for (field_label, val) in [
        ("author_name", form.author_name.as_str()),
        ("author_email", form.author_email.as_deref().unwrap_or("")),
        ("body", form.body.as_str()),
    ] {
        if let Some(attack) = security::detect_malicious_payload(val) {
            security::record_blocked_attack(&request, "komentar_berita", attack, val).await;
            if field_label == "author_name" {
                invalid!(author_name => "Input ditolak oleh sistem keamanan karena mengandung pola skrip atau karakter berbahaya.");
            }
            invalid!(body => "Komentar ditolak oleh sistem keamanan karena mengandung kode skrip atau karakter berbahaya. Gunakan teks biasa saja.");
        }
    }

    let author_name = security::strict_sanitize_plain(&form.author_name, 120);
    let body = security::strict_sanitize_multiline(&form.body, 2000);
    if author_name.chars().count() < 2 {
        invalid!(author_name => "Nama lengkap minimal 2 karakter valid.");
    }
    if body.chars().count() < 5 {
        invalid!(body => "Isi komentar minimal 5 karakter valid.");
    }

    let author_email = form
        .author_email
        .as_deref()
        .map(|s| s.trim().to_lowercase().chars().take(160).collect::<String>())
        .filter(|s| !s.is_empty());

    if let Some(ref em) = author_email
        && (!em.contains('@') || !em.contains('.'))
    {
        invalid!(author_email => "Format email tidak valid.");
    }

    let created = create!(NewsComment {
        article_id: article.id,
        parent_id: form.parent_id,
        author_name: author_name.clone(),
        author_email,
        body,
        status: "pending",
        ip_address: Some(ip.clone()),
        user_agent: user_agent.clone(),
    })
    .await?;

    ActivityLog::record(
        "comment.submitted",
        format!(
            "Komentar baru dari \"{author_name}\" pada berita \"{}\" menunggu moderasi.",
            article.title
        ),
        None,
        Some(ip),
        user_agent,
        Some(json!({ "comment_id": created.id, "article_id": article.id })),
    )
    .await;

    Ok(Redirect::to(format!("/berita/{}", article.slug))
        .with("status", "Komentar Anda berhasil dikirim dan sedang menunggu moderasi administrator."))
}

fn sanitize_plain(raw: &str, max_len: usize) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut in_tag = false;
    for ch in raw.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag && !ch.is_control() => out.push(ch),
            _ => {}
        }
    }
    out.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(max_len)
        .collect()
}

fn sanitize_body(raw: &str, max_len: usize) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut in_tag = false;
    for ch in raw.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag && (!ch.is_control() || ch == '\n') => out.push(ch),
            _ => {}
        }
    }
    out.trim().chars().take(max_len).collect()
}
