use laravel::inertia::{self, Page, props};
use serde_json::json;

use crate::models::{GisDistrict, GisPoint, NewsArticle, NewsCategory, RegionalPotential};

pub async fn index() -> laravel::Result<Page> {
    GisDistrict::seed_defaults_if_empty().await?;
    RegionalPotential::seed_defaults_if_empty().await?;

    let districts = GisDistrict::query()
        .filter(GisDistrict::deleted_at.is_null())
        .order_by(GisDistrict::name.asc())
        .get()
        .await?;

    let raw_points = GisPoint::query()
        .filter(GisPoint::deleted_at.is_null() & GisPoint::is_active.eq(true))
        .order_by(GisPoint::category.asc())
        .order_by(GisPoint::name.asc())
        .get()
        .await?;

    // Sinkronisasi otomatis: titik Potensi Daerah yang memiliki koordinat ikut tampil di WebGIS /gis
    let potentials = RegionalPotential::query()
        .filter(RegionalPotential::deleted_at.is_null() & RegionalPotential::is_active.eq(true))
        .order_by(RegionalPotential::sort_order.asc())
        .get()
        .await?;

    let mut points: Vec<serde_json::Value> = Vec::new();

    // 1. Masukkan seluruh titik Potensi Daerah aktif yang memiliki koordinat (prioritas utama karena datanya lengkap)
    for pot in &potentials {
        let (Some(lat), Some(lng)) = (pot.latitude, pot.longitude) else {
            continue;
        };
        points.push(json!({
            "id": format!("pot-{}", pot.id),
            "name": pot.title,
            "category": pot.sector,
            "district_name": pot.district_name,
            "latitude": lat,
            "longitude": lng,
            "address": format!("Potensi Daerah • Kecamatan {}", pot.district_name),
            "description": pot.summary,
            "source": "potensi",
        }));
    }

    // 2. Masukkan titik GIS manual yang tidak duplikat (koordinat + kategori sama, atau nama sama) dengan Potensi Daerah
    for p in &raw_points {
        let norm_cat = match p.category.as_str() {
            "wisata" => "pariwisata",
            "ekonomi" => "umkm",
            other => other,
        };
        let is_covered_by_potential = potentials.iter().any(|pot| {
            let same_title = pot.title.trim().eq_ignore_ascii_case(p.name.trim());
            let same_coord_and_cat = match (pot.latitude, pot.longitude) {
                (Some(lat), Some(lng)) => {
                    (lat - p.latitude).abs() < 0.0005
                        && (lng - p.longitude).abs() < 0.0005
                        && pot.sector == norm_cat
                }
                _ => false,
            };
            same_title || same_coord_and_cat
        });
        if is_covered_by_potential {
            continue;
        }
        points.push(json!({
            "id": p.id,
            "name": p.name,
            "category": norm_cat,
            "district_name": p.district_name,
            "latitude": p.latitude,
            "longitude": p.longitude,
            "address": p.address,
            "description": p.description,
            "source": "gis",
        }));
    }

    // Berita terkait tata ruang & pengembangan wilayah (Bidang IPW)
    let ipw_cat = NewsCategory::query()
        .filter(NewsCategory::slug.eq("ipw") & NewsCategory::deleted_at.is_null())
        .first()
        .await?;

    let raw_news = if let Some(cat) = ipw_cat {
        NewsArticle::query()
            .filter(
                NewsArticle::category_id.eq(cat.id)
                    & NewsArticle::is_published.eq(true)
                    & NewsArticle::deleted_at.is_null(),
            )
            .order_by(NewsArticle::published_at.desc())
            .limit(3)
            .get()
            .await?
    } else {
        NewsArticle::query()
            .filter(NewsArticle::is_published.eq(true) & NewsArticle::deleted_at.is_null())
            .order_by(NewsArticle::published_at.desc())
            .limit(3)
            .get()
            .await?
    };

    let gis_news: Vec<serde_json::Value> = raw_news
        .iter()
        .map(|a| {
            json!({
                "id": a.id,
                "title": a.title,
                "slug": a.slug,
                "excerpt": a.excerpt,
                "featured_image": a.featured_image,
                "published_at": a.published_at.unwrap_or(a.created_at),
            })
        })
        .collect();

    Ok(inertia::render(
        "Public/Gis",
        props! {
            districts,
            points,
            gisNews => gis_news,
        },
    ))
}
