use std::path::PathBuf;

use laravel::auth::Authenticated;
use laravel::http::{Response, UploadedFile, header};
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use rand::Rng;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::models::{ActivityLog, NewsArticle, RegionalDocument, SiteSetting, User};

const MAX_OG_IMAGE_BYTES: u64 = 4 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeoConfig {
    pub site_title: String,
    pub title_separator: String,
    pub meta_description: String,
    pub meta_keywords: String,
    pub canonical_base_url: String,
    pub robots_policy: String,
    pub og_site_name: String,
    pub og_title: String,
    pub og_description: String,
    pub og_image_path: String,
    pub twitter_card: String,
    pub twitter_handle: String,
    pub google_site_verification: String,
    pub bing_site_verification: String,
    pub organization_name: String,
    pub organization_alt_name: String,
    pub organization_address: String,
    pub sitemap_enabled: bool,
}

impl Default for SeoConfig {
    fn default() -> Self {
        Self {
            site_title: "BAPPERIDA Kabupaten Pringsewu - Badan Perencanaan Pembangunan, Riset dan Inovasi Daerah".to_owned(),
            title_separator: " - ".to_owned(),
            meta_description: "Portal resmi BAPPERIDA Kabupaten Pringsewu. Akses dokumen perencanaan daerah (RPJPD, RPJMD, RKPD), riset tematik, publikasi 6 bidang, indeks inovasi (IID), dan layanan aspirasi publik terpadu.".to_owned(),
            meta_keywords: "BAPPERIDA Pringsewu, Bappeda Pringsewu, Kabupaten Pringsewu, RPJMD Pringsewu, RKPD Pringsewu, Indeks Inovasi Daerah, Perencanaan Pembangunan Lampung, Satu Data Pringsewu, SPAN LAPOR Pringsewu".to_owned(),
            canonical_base_url: "https://bapperida.pringsewukab.go.id".to_owned(),
            robots_policy: "index, follow, max-image-preview:large, max-snippet:-1, max-video-preview:-1".to_owned(),
            og_site_name: "BAPPERIDA Kabupaten Pringsewu".to_owned(),
            og_title: "BAPPERIDA Kabupaten Pringsewu".to_owned(),
            og_description: "Portal resmi Badan Perencanaan Pembangunan, Riset dan Inovasi Daerah Kabupaten Pringsewu.".to_owned(),
            og_image_path: "/images/hero/hero_welcome_arch.jpg".to_owned(),
            twitter_card: "summary_large_image".to_owned(),
            twitter_handle: "@bapperidapsw".to_owned(),
            google_site_verification: String::new(),
            bing_site_verification: String::new(),
            organization_name: "BAPPERIDA Kabupaten Pringsewu".to_owned(),
            organization_alt_name: "Badan Perencanaan Pembangunan, Riset dan Inovasi Daerah Kabupaten Pringsewu".to_owned(),
            organization_address: "Komplek Perkantoran Pemerintah Daerah Kabupaten Pringsewu, Pekon Klaten, Kecamatan Gadingrejo, Kabupaten Pringsewu, Lampung 35372".to_owned(),
            sitemap_enabled: true,
        }
    }
}

pub fn load_seo_config(settings: Option<&SiteSetting>) -> SeoConfig {
    let Some(s) = settings else {
        return SeoConfig::default();
    };
    let Some(raw) = s.seo_config_json.as_deref() else {
        return SeoConfig::default();
    };
    serde_json::from_str::<SeoConfig>(raw).unwrap_or_default()
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateSeoConfigInput {
    #[validate(required, min_length(5), max_length(180))]
    pub site_title: String,
    #[serde(default)]
    pub title_separator: Option<String>,
    #[validate(required, min_length(20), max_length(350))]
    pub meta_description: String,
    #[serde(default)]
    pub meta_keywords: Option<String>,
    #[validate(required, min_length(10), max_length(200))]
    pub canonical_base_url: String,
    #[serde(default)]
    pub robots_policy: Option<String>,
    #[serde(default)]
    pub og_site_name: Option<String>,
    #[serde(default)]
    pub og_title: Option<String>,
    #[serde(default)]
    pub og_description: Option<String>,
    #[serde(default)]
    pub og_image_path: Option<String>,
    #[serde(default)]
    pub twitter_card: Option<String>,
    #[serde(default)]
    pub twitter_handle: Option<String>,
    #[serde(default)]
    pub google_site_verification: Option<String>,
    #[serde(default)]
    pub bing_site_verification: Option<String>,
    #[serde(default)]
    pub organization_name: Option<String>,
    #[serde(default)]
    pub organization_alt_name: Option<String>,
    #[serde(default)]
    pub organization_address: Option<String>,
    #[serde(default)]
    pub sitemap_enabled: bool,
    #[validate(image, max_kilobytes(4096))]
    pub og_image_file: Option<UploadedFile>,
}

fn clean_text(raw: &str, max_len: usize) -> String {
    raw.replace(['<', '>'], "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(max_len)
        .collect()
}

pub async fn edit() -> laravel::Result<Page> {
    let settings = SiteSetting::current_or_seed().await?;
    let seo_config = load_seo_config(Some(&settings));

    let news_count = NewsArticle::query()
        .filter(NewsArticle::deleted_at.is_null() & NewsArticle::is_published.eq(true))
        .count()
        .await?;
    let docs_count = RegionalDocument::query()
        .filter(RegionalDocument::deleted_at.is_null() & RegionalDocument::is_published.eq(true))
        .count()
        .await?;

    let static_pages_count = 26usize;

    Ok(inertia::render(
        "Admin/Sistem/Seo",
        props! {
            seoConfig => seo_config,
            seoStats => json!({
                "static_pages": static_pages_count,
                "published_news": news_count,
                "public_documents": docs_count,
                "total_sitemap_urls": static_pages_count + (news_count as usize),
            }),
        },
    ))
}

pub async fn update_settings(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<UpdateSeoConfigInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();
    let mut settings = SiteSetting::current_or_seed().await?;
    let current = load_seo_config(Some(&settings));

    let og_image_path = match form.og_image_file {
        Some(file) => save_verified_og_image(file).await?,
        None => form
            .og_image_path
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty() && (s.starts_with('/') || s.starts_with("https://")))
            .map(|s| s.chars().take(300).collect::<String>())
            .unwrap_or(current.og_image_path),
    };

    let base_url = form
        .canonical_base_url
        .trim()
        .trim_end_matches('/')
        .to_owned();
    let canonical_base_url = if base_url.starts_with("https://") || base_url.starts_with("http://") {
        base_url.chars().take(200).collect()
    } else {
        "https://bapperida.pringsewukab.go.id".to_owned()
    };

    let twitter_card = match form.twitter_card.as_deref().unwrap_or("summary_large_image") {
        "summary" => "summary".to_owned(),
        _ => "summary_large_image".to_owned(),
    };

    let next_cfg = SeoConfig {
        site_title: clean_text(&form.site_title, 180),
        title_separator: form
            .title_separator
            .as_deref()
            .map(|s| s.chars().take(10).collect::<String>())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| " - ".to_owned()),
        meta_description: clean_text(&form.meta_description, 350),
        meta_keywords: clean_text(form.meta_keywords.as_deref().unwrap_or(""), 500),
        canonical_base_url,
        robots_policy: clean_text(
            form.robots_policy
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or("index, follow, max-image-preview:large, max-snippet:-1, max-video-preview:-1"),
            160,
        ),
        og_site_name: clean_text(
            form.og_site_name
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or("BAPPERIDA Kabupaten Pringsewu"),
            120,
        ),
        og_title: clean_text(
            form.og_title
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or(&form.site_title),
            180,
        ),
        og_description: clean_text(
            form.og_description
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or(&form.meta_description),
            350,
        ),
        og_image_path,
        twitter_card,
        twitter_handle: clean_text(form.twitter_handle.as_deref().unwrap_or("@bapperidapsw"), 60),
        google_site_verification: clean_text(
            form.google_site_verification.as_deref().unwrap_or(""),
            160,
        ),
        bing_site_verification: clean_text(
            form.bing_site_verification.as_deref().unwrap_or(""),
            160,
        ),
        organization_name: clean_text(
            form.organization_name
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or("BAPPERIDA Kabupaten Pringsewu"),
            140,
        ),
        organization_alt_name: clean_text(
            form.organization_alt_name
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or("Badan Perencanaan Pembangunan, Riset dan Inovasi Daerah Kabupaten Pringsewu"),
            220,
        ),
        organization_address: clean_text(
            form.organization_address.as_deref().unwrap_or(""),
            300,
        ),
        sitemap_enabled: form.sitemap_enabled,
    };

    let serialized = serde_json::to_string(&next_cfg).unwrap_or_else(|_| "{}".to_owned());

    update!(settings {
        seo_config_json: Some(serialized),
        updated_by: Some(user.id),
    })
    .await?;

    let ip = Some(request.ip().to_string());
    let ua = request.header("user-agent").map(|s| s.chars().take(500).collect());
    ActivityLog::record(
        "seo_settings.updated",
        "Memperbarui konfigurasi Pengaturan SEO, Open Graph & Sitemap portal.".to_owned(),
        Some(user.id),
        ip,
        ua,
        Some(json!({
            "canonical_base_url": next_cfg.canonical_base_url,
            "sitemap_enabled": next_cfg.sitemap_enabled,
        })),
    )
    .await;

    Ok(redirect!(edit).with("status", "Pengaturan SEO berhasil disimpan dan langsung aktif di portal publik."))
}

async fn save_verified_og_image(file: UploadedFile) -> laravel::Result<String> {
    if file.size() == 0 || file.size() > MAX_OG_IMAGE_BYTES {
        invalid!(og_image_file => "Ukuran gambar Open Graph maksimal 4 MB.");
    }
    let bytes = file.bytes().await?;
    let ext = if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
        "jpg"
    } else if bytes.len() >= 8 && bytes[..8] == [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A] {
        "png"
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        "webp"
    } else {
        invalid!(og_image_file => "Format gambar OG tidak valid. Gunakan JPG, PNG, atau WebP asli.");
    };

    let hex: String = {
        let mut rng = rand::rng();
        let rnd: [u8; 10] = rng.random();
        rnd.iter().map(|b| format!("{b:02x}")).collect()
    };
    let filename = format!("og_seo_{hex}.{ext}");
    let dir = PathBuf::from("public").join("uploads").join("seo");
    tokio::fs::create_dir_all(&dir).await?;
    tokio::fs::write(dir.join(&filename), &bytes).await?;
    Ok(format!("/uploads/seo/{filename}"))
}

pub async fn sitemap_xml() -> laravel::Result<Response> {
    let settings = SiteSetting::current_or_seed().await?;
    let cfg = load_seo_config(Some(&settings));
    let base = cfg.canonical_base_url.trim_end_matches('/');

    let static_paths: &[(&str, &str, &str)] = &[
        ("/", "daily", "1.0"),
        ("/profil/bapperida", "monthly", "0.8"),
        ("/profil/visi-misi", "monthly", "0.8"),
        ("/profil/struktur-organisasi", "monthly", "0.8"),
        ("/profil/tupoksi", "monthly", "0.8"),
        ("/profil/pejabat", "monthly", "0.8"),
        ("/profil/statistik-pegawai", "monthly", "0.7"),
        ("/profil/kontak", "monthly", "0.8"),
        ("/dokumen/perencanaan", "weekly", "0.9"),
        ("/dokumen/kajian", "weekly", "0.8"),
        ("/dokumen/analisis", "weekly", "0.8"),
        ("/laporan/iid", "monthly", "0.8"),
        ("/laporan/idsd", "monthly", "0.8"),
        ("/laporan/ipkd", "monthly", "0.8"),
        ("/laporan/lakip", "monthly", "0.8"),
        ("/berita", "daily", "0.9"),
        ("/agenda", "weekly", "0.8"),
        ("/penghargaan", "monthly", "0.7"),
        ("/capaian-pembangunan", "monthly", "0.8"),
        ("/prioritas-daerah", "monthly", "0.8"),
        ("/prioritas-nasional", "monthly", "0.7"),
        ("/potensi-daerah", "monthly", "0.8"),
        ("/sdgs-daerah", "monthly", "0.8"),
        ("/stunting", "monthly", "0.8"),
        ("/spm", "monthly", "0.8"),
        ("/kemiskinan", "monthly", "0.8"),
        ("/riset-dan-inovasi", "weekly", "0.8"),
        ("/swara-bapperida", "weekly", "0.7"),
        ("/e-musrenbang", "weekly", "0.9"),
        ("/audit-sppg", "weekly", "0.9"),
        ("/layanan", "monthly", "0.8"),
        ("/pengajuan-data", "monthly", "0.8"),
        ("/ikm", "monthly", "0.8"),
    ];

    let news = NewsArticle::query()
        .filter(NewsArticle::deleted_at.is_null() & NewsArticle::is_published.eq(true))
        .order_by(NewsArticle::published_at.desc())
        .limit(500)
        .get()
        .await?;

    let mut xml = String::with_capacity(16 * 1024);
    xml.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    xml.push_str("<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n");

    if cfg.sitemap_enabled {
        for (path, freq, prio) in static_paths {
            xml.push_str(&format!(
                "  <url>\n    <loc>{base}{path}</loc>\n    <changefreq>{freq}</changefreq>\n    <priority>{prio}</priority>\n  </url>\n"
            ));
        }

        for item in &news {
            let lastmod = item.updated_at.to_string();
            let date_only = if lastmod.len() >= 10 { &lastmod[0..10] } else { &lastmod };
            xml.push_str(&format!(
                "  <url>\n    <loc>{base}/berita/{}</loc>\n    <lastmod>{date_only}</lastmod>\n    <changefreq>weekly</changefreq>\n    <priority>0.7</priority>\n  </url>\n",
                item.slug
            ));
        }
    }

    xml.push_str("</urlset>\n");

    let mut res = Response::new(xml);
    res.headers_mut().insert(
        header::CONTENT_TYPE,
        "application/xml; charset=utf-8".parse().unwrap(),
    );
    Ok(res)
}

pub async fn robots_txt() -> laravel::Result<Response> {
    let settings = SiteSetting::current_or_seed().await?;
    let cfg = load_seo_config(Some(&settings));
    let base = cfg.canonical_base_url.trim_end_matches('/');

    let body = format!(
        "User-agent: *\nAllow: /\nDisallow: /admin/\nDisallow: /auth/\nDisallow: /api/\n\nSitemap: {base}/sitemap.xml\n"
    );

    let mut res = Response::new(body);
    res.headers_mut().insert(
        header::CONTENT_TYPE,
        "text/plain; charset=utf-8".parse().unwrap(),
    );
    Ok(res)
}
