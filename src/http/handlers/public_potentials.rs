use laravel::inertia::{self, Page, props};

use crate::models::{GisDistrict, GisPoint, PotentialMedia, RegionalPotential};

pub async fn index() -> laravel::Result<Page> {
    RegionalPotential::seed_defaults_if_empty().await?;
    GisDistrict::seed_defaults_if_empty().await?;

    let potentials = RegionalPotential::query()
        .filter(RegionalPotential::deleted_at.is_null() & RegionalPotential::is_active.eq(true))
        .order_by(RegionalPotential::sort_order.asc())
        .order_by(RegionalPotential::created_at.asc())
        .get()
        .await?;

    let media = PotentialMedia::query()
        .filter(PotentialMedia::deleted_at.is_null() & PotentialMedia::is_active.eq(true))
        .order_by(PotentialMedia::sort_order.asc())
        .order_by(PotentialMedia::created_at.desc())
        .get()
        .await?;

    let districts = GisDistrict::query()
        .filter(GisDistrict::deleted_at.is_null())
        .order_by(GisDistrict::name.asc())
        .get()
        .await?;

    // Sinkronisasi 2 arah: titik GIS aktif kategori ekonomi & wisata juga dikirim ke Peta Potensi Daerah
    let gis_points = GisPoint::query()
        .filter(GisPoint::deleted_at.is_null() & GisPoint::is_active.eq(true))
        .order_by(GisPoint::name.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "Public/PotensiDaerah",
        props! {
            potentials,
            media,
            districts,
            gisPoints => gis_points,
        },
    ))
}
