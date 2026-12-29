use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use serde_json::json;

use crate::models::{ActivityLog, GisDistrict, GisPoint, RegionalPotential, User};

#[laravel::input]
#[validate(authenticated)]
pub struct DistrictInput {
    pub population: i32,
    pub area_km2: f64,
    pub villages_count: i32,
    pub poverty_rate: f64,
    pub road_good_percent: f64,
    pub stunting_rate: f64,
    #[serde(default)]
    pub featured_potential: String,
    #[serde(default)]
    pub data_year: i32,
}

#[laravel::input]
#[validate(authenticated)]
pub struct GisPointInput {
    #[validate(required, min_length(3), max_length(200))]
    pub name: String,
    #[validate(required, min_length(2), max_length(40))]
    pub category: String,
    #[validate(required, min_length(2), max_length(100))]
    pub district_name: String,
    pub latitude: f64,
    pub longitude: f64,
    #[serde(default)]
    pub address: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub is_active: bool,
}

pub async fn index(_user: Authenticated<User>) -> laravel::Result<Page> {
    GisDistrict::seed_defaults_if_empty().await?;
    RegionalPotential::seed_defaults_if_empty().await?;

    let districts = GisDistrict::query()
        .filter(GisDistrict::deleted_at.is_null())
        .order_by(GisDistrict::name.asc())
        .get()
        .await?;

    let points = GisPoint::query()
        .filter(GisPoint::deleted_at.is_null())
        .order_by(GisPoint::created_at.desc())
        .get()
        .await?;

    // Titik koordinat yang tersinkron otomatis dari modul Potensi Daerah
    let raw_potentials = RegionalPotential::query()
        .filter(RegionalPotential::deleted_at.is_null())
        .order_by(RegionalPotential::sort_order.asc())
        .get()
        .await?;

    let synced_potentials: Vec<serde_json::Value> = raw_potentials
        .iter()
        .filter(|p| p.latitude.is_some() && p.longitude.is_some())
        .map(|p| {
            json!({
                "id": p.id,
                "name": p.title,
                "sector": p.sector,
                "district_name": p.district_name,
                "latitude": p.latitude,
                "longitude": p.longitude,
                "is_active": p.is_active,
            })
        })
        .collect();

    Ok(inertia::render(
        "Admin/Gis/Index",
        props! {
            districts,
            points,
            syncedPotentials => synced_potentials,
        },
    ))
}

pub async fn update_district(
    Authenticated(user): Authenticated<User>,
    mut district: GisDistrict,
    req: ValidRequest<DistrictInput>,
) -> laravel::Result<Redirect> {
    if district.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let (form, request) = req.into_parts();
    let did = district.id;
    let dname = district.name.clone();
    let potential = sanitize(&form.featured_potential, 255);
    let year = if form.data_year >= 2015 && form.data_year <= 2045 {
        form.data_year
    } else {
        district.data_year
    };

    update!(district {
        population: form.population.max(0),
        area_km2: form.area_km2.max(0.01),
        villages_count: form.villages_count.max(0),
        poverty_rate: form.poverty_rate.clamp(0.0, 100.0),
        road_good_percent: form.road_good_percent.clamp(0.0, 100.0),
        stunting_rate: form.stunting_rate.clamp(0.0, 100.0),
        featured_potential: potential,
        data_year: year,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "gis_district.updated",
        format!("Memperbarui data spasial Kecamatan {dname}."),
        Some(json!({ "id": did, "name": dname })),
    )
    .await;

    Ok(redirect!(index).with("status", "Data statistik kecamatan berhasil diperbarui."))
}

pub async fn store_point(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<GisPointInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();

    if form.latitude < -90.0 || form.latitude > 90.0 {
        invalid!(latitude => "Koordinat latitude harus di antara -90 hingga 90.");
    }
    if form.longitude < -180.0 || form.longitude > 180.0 {
        invalid!(longitude => "Koordinat longitude harus di antara -180 hingga 180.");
    }

    let name = sanitize(&form.name, 200);
    let category = normalize_category(&form.category);
    let district_name = sanitize(&form.district_name, 100);
    let address = sanitize(&form.address, 255);
    let description = form
        .description
        .as_deref()
        .map(|s| sanitize(s, 600))
        .filter(|s| !s.is_empty());

    let created = create!(GisPoint {
        name: name.clone(),
        category: category.to_owned(),
        district_name,
        latitude: form.latitude,
        longitude: form.longitude,
        address,
        description,
        is_active: form.is_active,
        created_by: Some(user.id),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "gis_point.created",
        format!("Menambahkan titik lokasi GIS: \"{name}\"."),
        Some(json!({ "id": created.id, "lat": form.latitude, "lng": form.longitude })),
    )
    .await;

    Ok(redirect!(index).with("status", "Titik lokasi GIS berhasil ditambahkan."))
}

pub async fn update_point(
    Authenticated(user): Authenticated<User>,
    mut point: GisPoint,
    req: ValidRequest<GisPointInput>,
) -> laravel::Result<Redirect> {
    if point.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let (form, request) = req.into_parts();
    if form.latitude < -90.0 || form.latitude > 90.0 {
        invalid!(latitude => "Koordinat latitude harus di antara -90 hingga 90.");
    }
    if form.longitude < -180.0 || form.longitude > 180.0 {
        invalid!(longitude => "Koordinat longitude harus di antara -180 hingga 180.");
    }

    let pid = point.id;
    let name = sanitize(&form.name, 200);
    let category = normalize_category(&form.category);
    let district_name = sanitize(&form.district_name, 100);
    let address = sanitize(&form.address, 255);
    let description = form
        .description
        .as_deref()
        .map(|s| sanitize(s, 600))
        .filter(|s| !s.is_empty());

    update!(point {
        name: name.clone(),
        category: category.to_owned(),
        district_name,
        latitude: form.latitude,
        longitude: form.longitude,
        address,
        description,
        is_active: form.is_active,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "gis_point.updated",
        format!("Memperbarui titik lokasi GIS: \"{name}\"."),
        Some(json!({ "id": pid })),
    )
    .await;

    Ok(redirect!(index).with("status", "Titik lokasi GIS berhasil diperbarui."))
}

pub async fn toggle_point(
    Authenticated(user): Authenticated<User>,
    mut point: GisPoint,
    request: Request,
) -> laravel::Result<Redirect> {
    if point.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let next_active = !point.is_active;
    let pid = point.id;
    let name = point.name.clone();

    update!(point {
        is_active: next_active,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "gis_point.toggled",
        format!(
            "{} titik GIS: \"{name}\".",
            if next_active { "Mengaktifkan" } else { "Menyembunyikan" }
        ),
        Some(json!({ "id": pid, "is_active": next_active })),
    )
    .await;

    Ok(redirect!(index).with("status", "Status titik lokasi GIS diperbarui."))
}

pub async fn destroy_point(
    Authenticated(user): Authenticated<User>,
    mut point: GisPoint,
    request: Request,
) -> laravel::Result<Redirect> {
    if point.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let pid = point.id;
    let name = point.name.clone();

    update!(point {
        is_active: false,
        deleted_at: Some(laravel::now()),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "gis_point.deleted",
        format!("Menghapus (soft-delete) titik GIS: \"{name}\"."),
        Some(json!({ "id": pid })),
    )
    .await;

    Ok(redirect!(index).with("status", "Titik lokasi GIS berhasil dihapus."))
}

fn normalize_category(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "pemerintahan" => "pemerintahan",
        "infrastruktur" => "infrastruktur",
        "kesehatan" => "kesehatan",
        "pertanian" => "pertanian",
        "perikanan" => "perikanan",
        "umkm" | "ekonomi" => "umkm",
        "pariwisata" | "wisata" => "pariwisata",
        _ => "pemerintahan",
    }
}

fn sanitize(raw: &str, max_len: usize) -> String {
    raw.chars()
        .filter(|c| !matches!(c, '<' | '>' | '\0') && !c.is_control())
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(max_len)
        .collect()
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
