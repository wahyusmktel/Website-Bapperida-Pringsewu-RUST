use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde_json::json;

use crate::models::{
    Agenda, DevelopmentAchievement, DevelopmentTrend, GisDistrict, HeroSlide, NewsArticle,
    NewsCategory, PovertyTrend, ShortcutMenu, SiteSetting, StuntingTrend,
};

pub async fn home() -> laravel::Result<Page> {
    let regular_slides = HeroSlide::query()
        .filter(HeroSlide::deleted_at.is_null() & HeroSlide::is_active.eq(true))
        .order_by(HeroSlide::sort_order.asc())
        .order_by(HeroSlide::created_at.desc())
        .get()
        .await?;

    let shortcuts = ShortcutMenu::query()
        .filter(ShortcutMenu::deleted_at.is_null() & ShortcutMenu::is_active.eq(true))
        .order_by(ShortcutMenu::sort_order.asc())
        .order_by(ShortcutMenu::created_at.asc())
        .get()
        .await?;

    let categories = NewsCategory::query()
        .filter(NewsCategory::deleted_at.is_null())
        .order_by(NewsCategory::sort_order.asc())
        .get()
        .await?;

    let cat_map: HashMap<Uuid, &NewsCategory> = categories.iter().map(|c| (c.id, c)).collect();

    // Berita yang dipilih untuk tampil di Hero Slider paling awal
    let hero_news = NewsArticle::query()
        .filter(
            NewsArticle::deleted_at.is_null()
                & NewsArticle::is_published.eq(true)
                & NewsArticle::show_in_hero_slider.eq(true),
        )
        .order_by(NewsArticle::published_at.desc())
        .order_by(NewsArticle::created_at.desc())
        .limit(5)
        .get()
        .await?;

    let mut hero_slides: Vec<serde_json::Value> = hero_news
        .iter()
        .map(|a| {
            let cat = cat_map.get(&a.category_id);
            let cat_code = cat.map(|c| c.code.as_str()).unwrap_or("UMUM");
            let cat_name = cat.map(|c| c.name.as_str()).unwrap_or("Umum");
            let cat_slug = cat.map(|c| c.slug.as_str()).unwrap_or("umum");

            json!({
                "id": format!("news-{}", a.id),
                "tag": format!("Berita Utama • Bidang {cat_code}"),
                "title": a.title,
                "highlight": "",
                "description": a.excerpt,
                "landmark": cat_name,
                "landmark_subtitle": "Publikasi Resmi BAPPERIDA Kabupaten Pringsewu",
                "landmark_badge": format!("Berita Bidang {cat_code}"),
                "image_path": a.featured_image.as_deref().unwrap_or("/images/hero/hero_welcome_arch.jpg"),
                "primary_cta_label": "Baca Berita Selengkapnya",
                "primary_cta_href": format!("/berita/{}", a.slug),
                "secondary_cta_label": format!("Berita Bidang {cat_code}"),
                "secondary_cta_href": format!("/berita/{cat_slug}"),
                "quick_stat_label": "Bidang Publikasi",
                "quick_stat_value": cat_code,
                "quick_stat_desc": cat_name,
            })
        })
        .collect();

    for slide in &regular_slides {
        hero_slides.push(json!(slide));
    }

    let raw_news = NewsArticle::query()
        .filter(NewsArticle::deleted_at.is_null() & NewsArticle::is_published.eq(true))
        .order_by(NewsArticle::is_featured.desc())
        .order_by(NewsArticle::published_at.desc())
        .order_by(NewsArticle::created_at.desc())
        .limit(12)
        .get()
        .await?;

    let latest_news: Vec<serde_json::Value> = raw_news
        .iter()
        .map(|a| {
            let cat = cat_map.get(&a.category_id);
            let ts = a.published_at.unwrap_or(a.created_at);
            json!({
                "id": a.id,
                "title": a.title,
                "slug": a.slug,
                "excerpt": a.excerpt,
                "category_name": cat.map(|c| c.name.as_str()).unwrap_or("Umum"),
                "category_code": cat.map(|c| c.code.as_str()).unwrap_or("UMUM"),
                "category_slug": cat.map(|c| c.slug.as_str()).unwrap_or("umum"),
                "featured_image": a.featured_image,
                "published_at": ts,
                "views_count": a.views_count,
                "is_featured": a.is_featured,
            })
        })
        .collect();

    // 5 Agenda terkini yang sedang berjalan atau akan datang
    let now: Timestamp = laravel::now().into();
    let mut raw_agendas = Agenda::query()
        .filter(
            Agenda::deleted_at.is_null()
                & Agenda::is_published.eq(true)
                & Agenda::end_at.ge(now),
        )
        .order_by(Agenda::start_at.asc())
        .limit(5)
        .get()
        .await?;

    raw_agendas.sort_by(|a, b| {
        let ra = if a.status_at(now) == "ongoing" { 0_u8 } else { 1_u8 };
        let rb = if b.status_at(now) == "ongoing" { 0_u8 } else { 1_u8 };
        ra.cmp(&rb).then_with(|| a.start_at.cmp(&b.start_at))
    });

    let upcoming_agendas: Vec<serde_json::Value> = raw_agendas
        .iter()
        .map(|a| {
            json!({
                "id": a.id,
                "title": a.title,
                "slug": a.slug,
                "category": a.category,
                "organizer": a.organizer,
                "location": a.location,
                "summary": a.summary,
                "start_at": a.start_at,
                "end_at": a.end_at,
                "status": a.status_at(now),
            })
        })
        .collect();

    // Data Statistik & Grafik Beranda (Sumber Asli: Capaian, Kemiskinan, Stunting & WebGIS)
    let site_settings = SiteSetting::current_or_seed().await.ok();
    let home_stats_config =
        crate::http::handlers::admin_home_stats::load_home_stats_config(site_settings.as_ref());

    let _ = DevelopmentAchievement::seed_defaults_if_empty().await;
    let _ = PovertyTrend::seed_defaults_if_empty().await;
    let _ = StuntingTrend::seed_defaults_if_empty().await;
    let _ = GisDistrict::seed_defaults_if_empty().await;

    let development_trends = DevelopmentTrend::query()
        .filter(DevelopmentTrend::deleted_at.is_null())
        .order_by(DevelopmentTrend::sort_order.asc())
        .order_by(DevelopmentTrend::year.asc())
        .get()
        .await
        .unwrap_or_default();

    let poverty_trends = PovertyTrend::query()
        .filter(PovertyTrend::deleted_at.is_null())
        .order_by(PovertyTrend::year.asc())
        .get()
        .await
        .unwrap_or_default();

    let stunting_trends = StuntingTrend::query()
        .filter(StuntingTrend::deleted_at.is_null())
        .order_by(StuntingTrend::year.asc())
        .get()
        .await
        .unwrap_or_default();

    let gis_districts = GisDistrict::query()
        .filter(GisDistrict::deleted_at.is_null())
        .order_by(GisDistrict::name.asc())
        .get()
        .await
        .unwrap_or_default();

    let featured_docs: Vec<serde_json::Value> = vec![];
    let indexes: Vec<serde_json::Value> = vec![];
    let head_official = json!({
        "name": "Dr. IMAM FATKUROJI, S.STP., M.IP",
        "position": "Kepala BAPPERIDA Kabupaten Pringsewu",
        "nip": "19841110 200312 1 001",
    });

    Ok(inertia::render(
        "Public/Home",
        props! {
            heroSlides => hero_slides,
            shortcuts,
            categories,
            latestNews => latest_news,
            upcomingAgendas => upcoming_agendas,
            featuredDocuments => featured_docs,
            indexes,
            headOfficial => head_official,
            homeStatsConfig => home_stats_config,
            developmentTrends => development_trends,
            povertyTrends => poverty_trends,
            stuntingTrends => stunting_trends,
            gisDistricts => gis_districts,
        },
    ))
}
