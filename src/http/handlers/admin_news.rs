use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::validation::{ValidRequest, invalid};
use rand::Rng;
use serde_json::json;

use crate::models::{ActivityLog, NewsArticle, NewsCategory, RunningText, User};

const MAX_IMAGE_BYTES: u64 = 4 * 1024 * 1024; // 4 MB

#[laravel::input]
#[validate(authenticated)]
pub struct InlineImageUploadInput {
    #[validate(required, image, max_kilobytes(4096))]
    pub image: UploadedFile,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewsArticleInput {
    #[validate(required)]
    pub category_id: Uuid,
    #[validate(required, min_length(5), max_length(255))]
    pub title: String,
    #[validate(required, min_length(10), max_length(600))]
    pub excerpt: String,
    #[validate(required, min_length(20))]
    pub content: String,
    #[serde(default)]
    pub meta_description: Option<String>,
    #[serde(default)]
    pub is_published: bool,
    #[serde(default)]
    pub is_featured: bool,
    #[serde(default)]
    pub show_in_hero_slider: bool,
    #[serde(default)]
    pub show_in_running_text: bool,
    #[serde(default)]
    pub allow_comments: bool,
    #[validate(image, max_kilobytes(4096))]
    pub featured_image_file: Option<UploadedFile>,
}

pub async fn index(_user: Authenticated<User>) -> laravel::Result<Page> {
    NewsArticle::seed_defaults_if_empty().await?;

    let categories = NewsCategory::query()
        .filter(NewsCategory::deleted_at.is_null())
        .order_by(NewsCategory::sort_order.asc())
        .get()
        .await?;

    let cat_map: HashMap<Uuid, &NewsCategory> = categories.iter().map(|c| (c.id, c)).collect();

    let raw_articles = NewsArticle::query()
        .filter(NewsArticle::deleted_at.is_null())
        .order_by(NewsArticle::published_at.desc())
        .order_by(NewsArticle::created_at.desc())
        .get()
        .await?;

    let active_running_links: HashSet<String> = RunningText::query()
        .filter(RunningText::deleted_at.is_null() & RunningText::is_active.eq(true))
        .get()
        .await
        .unwrap_or_default()
        .into_iter()
        .filter_map(|rt| rt.link_url)
        .collect();

    let articles: Vec<serde_json::Value> = raw_articles
        .iter()
        .map(|a| {
            let cat = cat_map.get(&a.category_id);
            let news_url = format!("/berita/{}", a.slug);
            json!({
                "id": a.id,
                "category_id": a.category_id,
                "category_code": cat.map(|c| c.code.as_str()).unwrap_or("UMUM"),
                "category_name": cat.map(|c| c.name.as_str()).unwrap_or("Umum"),
                "category_slug": cat.map(|c| c.slug.as_str()).unwrap_or("umum"),
                "title": a.title,
                "slug": a.slug,
                "excerpt": a.excerpt,
                "content": a.content,
                "featured_image": a.featured_image,
                "meta_description": a.meta_description,
                "views_count": a.views_count,
                "is_published": a.is_published,
                "is_featured": a.is_featured,
                "show_in_hero_slider": a.show_in_hero_slider,
                "show_in_running_text": active_running_links.contains(&news_url),
                "allow_comments": a.allow_comments,
                "published_at": a.published_at,
                "created_at": a.created_at,
            })
        })
        .collect();

    Ok(inertia::render(
        "Admin/News/Index",
        props! {
            articles,
            categories,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<NewsArticleInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();

    let cat_exists = NewsCategory::query()
        .filter(NewsCategory::id.eq(form.category_id) & NewsCategory::deleted_at.is_null())
        .first()
        .await?;
    if cat_exists.is_none() {
        invalid!(category_id => "Kategori bidang yang dipilih tidak valid.");
    }

    let featured_image = match form.featured_image_file {
        Some(file) => Some(save_verified_news_image(file).await?),
        None => None,
    };

    let title = sanitize_plain_text(&form.title, 255);
    let excerpt = sanitize_plain_text(&form.excerpt, 600);
    let content = sanitize_article_body(&form.content);
    let meta_description = form
        .meta_description
        .as_deref()
        .map(|s| sanitize_plain_text(s, 320))
        .filter(|s| !s.is_empty())
        .or_else(|| Some(excerpt.chars().take(160).collect()));

    let slug = generate_unique_slug(&title, None).await?;
    let published_at: Option<Timestamp> = if form.is_published {
        Some(laravel::now().into())
    } else {
        None
    };

    let created = create!(NewsArticle {
        category_id: form.category_id,
        title: title.clone(),
        slug: slug.clone(),
        excerpt,
        content,
        featured_image,
        meta_description,
        is_published: form.is_published,
        is_featured: form.is_featured,
        show_in_hero_slider: form.show_in_hero_slider,
        allow_comments: form.allow_comments,
        published_at,
        created_by: Some(user.id),
        updated_by: Some(user.id),
    })
    .await?;

    let _ = sync_news_running_text(
        None,
        &slug,
        &title,
        form.is_published && form.show_in_running_text,
        user.id,
    )
    .await;

    record_log(
        &request,
        &user,
        "news.created",
        format!("Menerbitkan berita baru: \"{title}\"."),
        Some(json!({ "id": created.id, "slug": slug, "is_published": form.is_published })),
    )
    .await;

    Ok(redirect!(index).with("status", "Berita berhasil ditambahkan."))
}

pub async fn update_item(
    Authenticated(user): Authenticated<User>,
    mut news_article: NewsArticle,
    req: ValidRequest<NewsArticleInput>,
) -> laravel::Result<Redirect> {
    if news_article.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let (form, request) = req.into_parts();

    let cat_exists = NewsCategory::query()
        .filter(NewsCategory::id.eq(form.category_id) & NewsCategory::deleted_at.is_null())
        .first()
        .await?;
    if cat_exists.is_none() {
        invalid!(category_id => "Kategori bidang yang dipilih tidak valid.");
    }

    let featured_image = match form.featured_image_file {
        Some(file) => Some(save_verified_news_image(file).await?),
        None => news_article.featured_image.clone(),
    };

    let article_id = news_article.id;
    let old_slug = news_article.slug.clone();
    let title = sanitize_plain_text(&form.title, 255);
    let excerpt = sanitize_plain_text(&form.excerpt, 600);
    let content = sanitize_article_body(&form.content);
    let meta_description = form
        .meta_description
        .as_deref()
        .map(|s| sanitize_plain_text(s, 320))
        .filter(|s| !s.is_empty())
        .or_else(|| Some(excerpt.chars().take(160).collect()));

    let slug = if title != news_article.title {
        generate_unique_slug(&title, Some(article_id)).await?
    } else {
        news_article.slug.clone()
    };

    let published_at = if form.is_published {
        news_article.published_at.or_else(|| Some(laravel::now().into()))
    } else {
        news_article.published_at
    };

    update!(news_article {
        category_id: form.category_id,
        title: title.clone(),
        slug: slug.clone(),
        excerpt,
        content,
        featured_image,
        meta_description,
        is_published: form.is_published,
        is_featured: form.is_featured,
        show_in_hero_slider: form.show_in_hero_slider,
        allow_comments: form.allow_comments,
        published_at,
        updated_by: Some(user.id),
    })
    .await?;

    let _ = sync_news_running_text(
        Some(&old_slug),
        &slug,
        &title,
        form.is_published && form.show_in_running_text,
        user.id,
    )
    .await;

    record_log(
        &request,
        &user,
        "news.updated",
        format!("Memperbarui berita: \"{title}\"."),
        Some(json!({ "id": article_id, "slug": slug })),
    )
    .await;

    Ok(redirect!(index).with("status", "Berita berhasil diperbarui."))
}

pub async fn toggle(
    Authenticated(user): Authenticated<User>,
    mut news_article: NewsArticle,
    request: Request,
) -> laravel::Result<Redirect> {
    if news_article.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let next_state = !news_article.is_published;
    let article_id = news_article.id;
    let slug = news_article.slug.clone();
    let title = news_article.title.clone();
    let next_pub = if next_state {
        news_article.published_at.or_else(|| Some(laravel::now().into()))
    } else {
        news_article.published_at
    };

    update!(news_article {
        is_published: next_state,
        published_at: next_pub,
        updated_by: Some(user.id),
    })
    .await?;

    if !next_state {
        let _ = sync_news_running_text(Some(&slug), &slug, &title, false, user.id).await;
    }

    let status_label = if next_state { "dipublikasikan" } else { "dijadikan draft" };
    record_log(
        &request,
        &user,
        "news.toggled",
        format!("Berita \"{title}\" {status_label}."),
        Some(json!({ "id": article_id, "is_published": next_state })),
    )
    .await;

    Ok(redirect!(index).with("status", format!("Berita berhasil {status_label}.")))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut news_article: NewsArticle,
    request: Request,
) -> laravel::Result<Redirect> {
    if news_article.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let article_id = news_article.id;
    let slug = news_article.slug.clone();
    let title = news_article.title.clone();

    update!(news_article {
        is_published: false,
        deleted_at: Some(laravel::now()),
        updated_by: Some(user.id),
    })
    .await?;

    let _ = sync_news_running_text(Some(&slug), &slug, &title, false, user.id).await;

    record_log(
        &request,
        &user,
        "news.deleted",
        format!("Menghapus (soft-delete) berita: \"{title}\"."),
        Some(json!({ "id": article_id })),
    )
    .await;

    Ok(redirect!(index).with("status", "Berita berhasil dihapus."))
}

async fn sync_news_running_text(
    old_slug: Option<&str>,
    new_slug: &str,
    title: &str,
    enabled: bool,
    actor_id: Uuid,
) -> laravel::Result<()> {
    let new_url = format!("/berita/{new_slug}");
    let old_url = old_slug.map(|s| format!("/berita/{s}"));

    let all_rt = RunningText::query()
        .filter(RunningText::deleted_at.is_null())
        .get()
        .await?;

    let mut matched: Vec<RunningText> = all_rt
        .into_iter()
        .filter(|rt| {
            rt.link_url.as_deref() == Some(new_url.as_str())
                || old_url
                    .as_deref()
                    .is_some_and(|u| rt.link_url.as_deref() == Some(u))
        })
        .collect();

    if enabled {
        if let Some(mut existing) = matched.pop() {
            let _ = update!(existing {
                content: title.to_owned(),
                link_url: Some(new_url),
                sort_order: 0,
                is_active: true,
                updated_by: Some(actor_id),
            })
            .await;
        } else {
            let _ = create!(RunningText {
                content: title.to_owned(),
                link_url: Some(new_url),
                sort_order: 0,
                is_active: true,
                created_by: Some(actor_id),
                updated_by: Some(actor_id),
            })
            .await;
        }
    } else {
        for mut item in matched {
            let _ = update!(item {
                is_active: false,
                deleted_at: Some(laravel::now()),
                updated_by: Some(actor_id),
            })
            .await;
        }
    }

    Ok(())
}

pub async fn upload_inline_image(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<InlineImageUploadInput>,
) -> laravel::Result<Json<serde_json::Value>> {
    let (form, request) = req.into_parts();
    let url = save_verified_news_image(form.image).await?;

    record_log(
        &request,
        &user,
        "news.inline_image_uploaded",
        format!("Mengunggah gambar sisipan artikel: {url}"),
        Some(json!({ "url": url })),
    )
    .await;

    Ok(Json(json!({ "url": url })))
}

async fn save_verified_news_image(file: UploadedFile) -> laravel::Result<String> {
    if file.size() == 0 || file.size() > MAX_IMAGE_BYTES {
        invalid!(featured_image_file => "Ukuran gambar tidak boleh kosong dan maksimal 4 MB.");
    }

    let bytes = file.bytes().await?;
    let Some(ext) = detect_safe_image_extension(&bytes) else {
        invalid!(featured_image_file => "Format gambar tidak valid. Hanya JPG, PNG, atau WebP asli.");
    };

    if let Some(mime) = file.content_type()
        && !matches!(mime, "image/jpeg" | "image/png" | "image/webp")
    {
        invalid!(featured_image_file => "Tipe konten gambar tidak valid (hanya JPG, PNG, WebP).");
    }

    let random_hex = generate_random_hex();
    let filename = format!("news_{random_hex}.{ext}");
    let dir = PathBuf::from("public").join("uploads").join("news");
    tokio::fs::create_dir_all(&dir).await?;
    tokio::fs::write(dir.join(&filename), &bytes).await?;

    Ok(format!("/uploads/news/{filename}"))
}

fn generate_random_hex() -> String {
    let mut rng = rand::rng();
    let bytes: [u8; 16] = rng.random();
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn detect_safe_image_extension(bytes: &[u8]) -> Option<&'static str> {
    if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
        return Some("jpg");
    }
    if bytes.len() >= 8 && bytes[..8] == [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A] {
        return Some("png");
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some("webp");
    }
    None
}

async fn generate_unique_slug(title: &str, ignore_id: Option<Uuid>) -> laravel::Result<String> {
    let base: String = title
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-");

    let base = if base.is_empty() {
        "berita-bapperida".to_owned()
    } else {
        base.chars().take(180).collect()
    };

    let mut candidate = base.clone();
    for suffix in 1..=50 {
        let found = NewsArticle::query()
            .filter(NewsArticle::slug.eq(&candidate))
            .first()
            .await?;

        match found {
            None => return Ok(candidate),
            Some(existing) if ignore_id == Some(existing.id) => return Ok(candidate),
            _ => candidate = format!("{base}-{suffix}"),
        }
    }

    Ok(format!("{base}-{}", &generate_random_hex()[..6]))
}

fn sanitize_plain_text(raw: &str, max_len: usize) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut in_tag = false;
    for ch in raw.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag && !ch.is_control() => out.push(ch),
            _ if !in_tag && (ch == '\n' || ch == '\r' || ch == '\t') => out.push(' '),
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

/// Strict HTML allowlist sanitizer (Anti-XSS Defense-in-Depth) untuk konten Rich Text Editor.
/// Mengizinkan tag pemformatan aman, <figure>/<figcaption>/<img> aman, serta <iframe> KHUSUS
/// dari domain embed resmi (YouTube, Instagram, TikTok, Facebook, X/Twitter).
fn sanitize_article_body(raw: &str) -> String {
    let stripped = strip_dangerous_blocks(raw);
    let mut out = String::with_capacity(stripped.len());
    let mut chars = stripped.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch == '\0' {
            continue;
        }
        if ch != '<' {
            out.push(ch);
            continue;
        }

        let mut tag_buf = String::new();
        for tc in chars.by_ref() {
            if tc == '>' {
                break;
            }
            tag_buf.push(tc);
        }

        let trimmed = tag_buf.trim();
        if trimmed.is_empty() || trimmed.starts_with('!') || trimmed.starts_with('?') {
            continue;
        }

        let is_closing = trimmed.starts_with('/');
        let inner = trimmed.trim_start_matches('/').trim_end_matches('/').trim();
        let mut parts = inner.splitn(2, char::is_whitespace);
        let tag_name = parts.next().unwrap_or("").to_ascii_lowercase();
        let rest_attrs = parts.next().unwrap_or("");

        let allowed = matches!(
            tag_name.as_str(),
            "p" | "br"
                | "div"
                | "strong"
                | "b"
                | "em"
                | "i"
                | "u"
                | "s"
                | "strike"
                | "h2"
                | "h3"
                | "h4"
                | "ul"
                | "ol"
                | "li"
                | "blockquote"
                | "hr"
                | "a"
                | "figure"
                | "figcaption"
                | "img"
                | "iframe"
        );

        if !allowed {
            continue;
        }

        if is_closing {
            if !matches!(tag_name.as_str(), "br" | "hr" | "img") {
                out.push_str(&format!("</{tag_name}>"));
            }
            continue;
        }

        if tag_name == "br" || tag_name == "hr" {
            out.push_str(&format!("<{tag_name}>"));
            continue;
        }

        if tag_name == "img" {
            if let Some(src) = extract_safe_img_src(rest_attrs) {
                let escaped_src = src.replace('"', "&quot;");
                let alt = extract_attr_value(rest_attrs, "alt")
                    .map(|a| sanitize_plain_text(&a, 240).replace('"', "&quot;"))
                    .unwrap_or_default();
                out.push_str(&format!(
                    "<img src=\"{escaped_src}\" alt=\"{alt}\" loading=\"lazy\">"
                ));
            }
            continue;
        }

        if tag_name == "iframe" {
            if let Some(src) = extract_safe_embed_iframe_src(rest_attrs) {
                let escaped_src = src.replace('"', "&quot;");
                let title = extract_attr_value(rest_attrs, "title")
                    .map(|t| sanitize_plain_text(&t, 120).replace('"', "&quot;"))
                    .unwrap_or_else(|| "Konten Embed Media".to_owned());
                out.push_str(&format!(
                    "<iframe src=\"{escaped_src}\" title=\"{title}\" loading=\"lazy\" allowfullscreen referrerpolicy=\"strict-origin-when-cross-origin\" allow=\"accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share\">"
                ));
            }
            continue;
        }

        let mut safe_attrs = String::new();

        // Izinkan class aman terbatas untuk figure & embed wrapper
        if let Some(class_val) = extract_safe_class(rest_attrs) {
            safe_attrs.push_str(&format!(" class=\"{class_val}\""));
        }

        // Izinkan text-align aman pada blok teks
        if matches!(
            tag_name.as_str(),
            "p" | "div" | "h2" | "h3" | "h4" | "blockquote" | "li" | "figcaption"
        ) {
            if let Some(align) = extract_safe_text_align(rest_attrs) {
                safe_attrs.push_str(&format!(" style=\"text-align: {align};\""));
            }
        }

        // Izinkan href aman hanya pada tag <a>
        if tag_name == "a" {
            if let Some(href) = extract_safe_href(rest_attrs) {
                let escaped_href = href.replace('"', "&quot;");
                safe_attrs.push_str(&format!(
                    " href=\"{escaped_href}\" target=\"_blank\" rel=\"noopener noreferrer\""
                ));
            }
        }

        out.push_str(&format!("<{tag_name}{safe_attrs}>"));
    }

    out.trim().to_owned()
}

fn strip_dangerous_blocks(input: &str) -> String {
    let mut current = input.to_owned();
    for tag in ["script", "style", "object", "embed", "svg"] {
        loop {
            let lower = current.to_ascii_lowercase();
            let open_pat = format!("<{tag}");
            let Some(start) = lower.find(&open_pat) else {
                break;
            };
            let close_pat = format!("</{tag}>");
            let end = lower[start..]
                .find(&close_pat)
                .map(|rel| start + rel + close_pat.len())
                .unwrap_or(current.len());
            current.replace_range(start..end, "");
        }
    }
    current
}

fn extract_attr_value(attrs: &str, name: &str) -> Option<String> {
    let lower = attrs.to_ascii_lowercase();
    let needle = format!("{name}=");
    let idx = lower.find(&needle)?;
    let after = attrs[idx + needle.len()..].trim_start();
    let val = if let Some(rest) = after.strip_prefix('"') {
        rest.split('"').next()?
    } else if let Some(rest) = after.strip_prefix('\'') {
        rest.split('\'').next()?
    } else {
        after.split_whitespace().next()?
    };
    Some(val.trim().to_owned())
}

fn extract_safe_class(attrs: &str) -> Option<String> {
    let raw = extract_attr_value(attrs, "class")?;
    let allowed_tokens: Vec<&str> = raw
        .split_whitespace()
        .filter(|tok| {
            matches!(
                *tok,
                "article-figure"
                    | "article-figure-medium"
                    | "article-embed"
                    | "embed-ratio-video"
                    | "embed-ratio-social"
                    | "embed-ratio-tiktok"
                    | "embed-caption"
            )
        })
        .collect();
    if allowed_tokens.is_empty() {
        None
    } else {
        Some(allowed_tokens.join(" "))
    }
}

fn extract_safe_img_src(attrs: &str) -> Option<String> {
    let val = extract_attr_value(attrs, "src")?;
    let lower = val.to_ascii_lowercase();
    if lower.starts_with("/uploads/news/")
        || lower.starts_with("/images/")
        || lower.starts_with("https://")
    {
        Some(val.chars().take(500).collect())
    } else {
        None
    }
}

fn extract_safe_embed_iframe_src(attrs: &str) -> Option<String> {
    let val = extract_attr_value(attrs, "src")?;
    let lower = val.to_ascii_lowercase();
    let allowed_prefixes = [
        "https://www.youtube.com/embed/",
        "https://www.youtube-nocookie.com/embed/",
        "https://www.instagram.com/",
        "https://www.tiktok.com/embed/",
        "https://www.facebook.com/plugins/",
        "https://platform.twitter.com/embed/",
        "https://twitframe.com/show",
    ];
    if allowed_prefixes.iter().any(|p| lower.starts_with(p)) {
        Some(val.chars().take(800).collect())
    } else {
        None
    }
}

fn extract_safe_text_align(attrs: &str) -> Option<&'static str> {
    let lower = attrs.to_ascii_lowercase();
    if lower.contains("text-align: justify") || lower.contains("text-align:justify") {
        Some("justify")
    } else if lower.contains("text-align: center") || lower.contains("text-align:center") {
        Some("center")
    } else if lower.contains("text-align: right") || lower.contains("text-align:right") {
        Some("right")
    } else if lower.contains("text-align: left") || lower.contains("text-align:left") {
        Some("left")
    } else {
        None
    }
}

fn extract_safe_href(attrs: &str) -> Option<String> {
    let lower = attrs.to_ascii_lowercase();
    let idx = lower.find("href=")?;
    let after = attrs[idx + 5..].trim_start();
    let val = if let Some(rest) = after.strip_prefix('"') {
        rest.split('"').next()?
    } else if let Some(rest) = after.strip_prefix('\'') {
        rest.split('\'').next()?
    } else {
        after.split_whitespace().next()?
    };

    let trimmed = val.trim();
    let lower_val = trimmed.to_ascii_lowercase();
    if lower_val.starts_with("https://")
        || lower_val.starts_with("http://")
        || lower_val.starts_with('/')
        || lower_val.starts_with("mailto:")
    {
        Some(trimmed.chars().take(500).collect())
    } else {
        None
    }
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
