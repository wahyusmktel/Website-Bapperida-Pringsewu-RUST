use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use serde_json::json;

use crate::models::{ActivityLog, ContactSetting, SiteSetting, User};

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateTopbarInput {
    #[serde(default)]
    pub show_topbar: bool,
    #[serde(default)]
    pub show_datetime: bool,
    #[serde(default)]
    pub show_language_switcher: bool,
    #[validate(required, min_length(4), max_length(16))]
    pub topbar_bg_color: String,
    #[serde(default)]
    pub tiktok_url: Option<String>,
    #[serde(default)]
    pub show_tiktok: bool,
    #[serde(default)]
    pub instagram_url: Option<String>,
    #[serde(default)]
    pub show_instagram: bool,
    #[serde(default)]
    pub facebook_url: Option<String>,
    #[serde(default)]
    pub show_facebook: bool,
    #[serde(default)]
    pub youtube_url: Option<String>,
    #[serde(default)]
    pub show_youtube: bool,
    #[serde(default)]
    pub office_phone: Option<String>,
    #[serde(default)]
    pub office_email: Option<String>,
}

pub async fn edit(_user: Authenticated<User>) -> laravel::Result<Page> {
    let settings = SiteSetting::current_or_seed().await?;

    Ok(inertia::render(
        "Admin/Beranda/Topbar",
        props! { settings },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<UpdateTopbarInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();

    // Validate hex color strictly (#RRGGBB)
    let color = form.topbar_bg_color.trim().to_owned();
    if !is_valid_hex_color(&color) {
        invalid!(topbar_bg_color => "Format warna harus menggunakan kode Hex 6 digit, contoh: #024425.");
    }

    // Validate every social media URL strictly (prevent javascript: / data: XSS injection)
    let tiktok_url = sanitize_http_url(form.tiktok_url.as_deref());
    if form.tiktok_url.as_deref().is_some_and(|v| !v.trim().is_empty()) && tiktok_url.is_none() {
        invalid!(tiktok_url => "Tautan TikTok harus diawali dengan https:// atau http://");
    }

    let instagram_url = sanitize_http_url(form.instagram_url.as_deref());
    if form.instagram_url.as_deref().is_some_and(|v| !v.trim().is_empty()) && instagram_url.is_none() {
        invalid!(instagram_url => "Tautan Instagram harus diawali dengan https:// atau http://");
    }

    let facebook_url = sanitize_http_url(form.facebook_url.as_deref());
    if form.facebook_url.as_deref().is_some_and(|v| !v.trim().is_empty()) && facebook_url.is_none() {
        invalid!(facebook_url => "Tautan Facebook harus diawali dengan https:// atau http://");
    }

    let youtube_url = sanitize_http_url(form.youtube_url.as_deref());
    if form.youtube_url.as_deref().is_some_and(|v| !v.trim().is_empty()) && youtube_url.is_none() {
        invalid!(youtube_url => "Tautan YouTube harus diawali dengan https:// atau http://");
    }

    let office_phone = form
        .office_phone
        .map(|s| s.trim().chars().take(64).collect::<String>())
        .filter(|s| !s.is_empty());

    let office_email = form
        .office_email
        .map(|s| s.trim().to_lowercase().chars().take(160).collect::<String>())
        .filter(|s| !s.is_empty());

    if let Some(ref email) = office_email
        && (!email.contains('@') || !email.contains('.'))
    {
        invalid!(office_email => "Format email resmi tidak valid.");
    }

    let mut setting = SiteSetting::current_or_seed().await?;
    update!(setting {
        show_topbar: form.show_topbar,
        show_datetime: form.show_datetime,
        show_language_switcher: form.show_language_switcher,
        topbar_bg_color: color.clone(),
        tiktok_url: tiktok_url.clone(),
        show_tiktok: form.show_tiktok,
        instagram_url: instagram_url.clone(),
        show_instagram: form.show_instagram,
        facebook_url: facebook_url.clone(),
        show_facebook: form.show_facebook,
        youtube_url: youtube_url.clone(),
        show_youtube: form.show_youtube,
        office_phone: office_phone.clone(),
        office_email: office_email.clone(),
        updated_by: Some(user.id),
    })
    .await?;

    // Sinkronisasi dua arah ke Pusat Kontak & Sosial Media (contact_settings)
    if let Ok(mut contact) = ContactSetting::current_or_seed().await {
        let next_phone = office_phone.clone().unwrap_or_else(|| contact.office_phone.clone());
        let next_email = office_email.clone().unwrap_or_else(|| contact.office_email.clone());
        let next_ig = instagram_url.clone().unwrap_or_else(|| contact.instagram_url.clone());
        let next_yt = youtube_url.clone().unwrap_or_else(|| contact.youtube_url.clone());
        let _ = update!(contact {
            office_phone: next_phone,
            office_email: next_email,
            instagram_url: next_ig,
            youtube_url: next_yt,
            updated_by: Some(user.id),
        })
        .await;
    }

    let ip = Some(request.ip().to_string());
    let user_agent = request.header("user-agent").map(|ua| {
        let s = ua.to_owned();
        if s.len() > 500 { s[..500].to_owned() } else { s }
    });

    ActivityLog::record(
        "topbar.updated",
        format!("Administrator {} memperbarui pengaturan Topbar & Sosial Media.", user.name),
        Some(user.id),
        ip,
        user_agent,
        Some(json!({
            "show_topbar": form.show_topbar,
            "topbar_bg_color": color,
            "show_tiktok": form.show_tiktok,
            "show_instagram": form.show_instagram,
            "show_facebook": form.show_facebook,
            "show_youtube": form.show_youtube,
        })),
    )
    .await;

    Ok(redirect!(edit).with("status", "Pengaturan Topbar & Sosial Media berhasil disimpan."))
}

fn is_valid_hex_color(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 7 && bytes[0] == b'#' && bytes[1..].iter().all(|b| b.is_ascii_hexdigit())
}

fn sanitize_http_url(raw: Option<&str>) -> Option<String> {
    let trimmed = raw?.trim();
    if trimmed.is_empty() {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();
    if (lower.starts_with("https://") || lower.starts_with("http://")) && trimmed.len() <= 500 {
        Some(trimmed.to_owned())
    } else {
        None
    }
}
