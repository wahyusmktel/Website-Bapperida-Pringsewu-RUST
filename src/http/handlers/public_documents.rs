use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use serde_json::json;

use crate::models::RegionalDocument;

pub async fn perencanaan() -> laravel::Result<Page> {
    RegionalDocument::seed_defaults_if_empty().await?;
    let documents = RegionalDocument::query()
        .filter(
            RegionalDocument::deleted_at.is_null()
                & RegionalDocument::is_published.eq(true)
                & RegionalDocument::category_slug.eq("perencanaan"),
        )
        .order_by(RegionalDocument::year.desc())
        .order_by(RegionalDocument::created_at.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "Public/DocumentsPerencanaan",
        props! {
            documents,
        },
    ))
}

pub async fn kajian() -> laravel::Result<Page> {
    RegionalDocument::seed_defaults_if_empty().await?;
    let documents = RegionalDocument::query()
        .filter(
            RegionalDocument::deleted_at.is_null()
                & RegionalDocument::is_published.eq(true)
                & RegionalDocument::category_slug.eq("kajian"),
        )
        .order_by(RegionalDocument::year.desc())
        .order_by(RegionalDocument::created_at.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "Public/DocumentsKajian",
        props! {
            documents,
        },
    ))
}

pub async fn analisis() -> laravel::Result<Page> {
    RegionalDocument::seed_defaults_if_empty().await?;
    let documents = RegionalDocument::query()
        .filter(
            RegionalDocument::deleted_at.is_null()
                & RegionalDocument::is_published.eq(true)
                & RegionalDocument::category_slug.eq("analisis"),
        )
        .order_by(RegionalDocument::year.desc())
        .order_by(RegionalDocument::created_at.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "Public/DocumentsAnalisis",
        props! {
            documents,
        },
    ))
}

pub async fn laporan_iid() -> laravel::Result<Page> {
    RegionalDocument::seed_laporan_iid_if_empty().await?;
    let documents = RegionalDocument::query()
        .filter(
            RegionalDocument::deleted_at.is_null()
                & RegionalDocument::is_published.eq(true)
                & RegionalDocument::category_slug.eq("laporan-iid"),
        )
        .order_by(RegionalDocument::year.desc())
        .order_by(RegionalDocument::created_at.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "Public/LaporanIid",
        props! {
            documents,
        },
    ))
}

pub async fn laporan_idsd() -> laravel::Result<Page> {
    RegionalDocument::seed_laporan_idsd_if_empty().await?;
    let documents = RegionalDocument::query()
        .filter(
            RegionalDocument::deleted_at.is_null()
                & RegionalDocument::is_published.eq(true)
                & RegionalDocument::category_slug.eq("laporan-idsd"),
        )
        .order_by(RegionalDocument::year.desc())
        .order_by(RegionalDocument::created_at.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "Public/LaporanIdsd",
        props! {
            documents,
        },
    ))
}

pub async fn laporan_ipkd() -> laravel::Result<Page> {
    RegionalDocument::seed_laporan_ipkd_if_empty().await?;
    let documents = RegionalDocument::query()
        .filter(
            RegionalDocument::deleted_at.is_null()
                & RegionalDocument::is_published.eq(true)
                & RegionalDocument::category_slug.eq("laporan-ipkd"),
        )
        .order_by(RegionalDocument::year.desc())
        .order_by(RegionalDocument::created_at.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "Public/LaporanIpkd",
        props! {
            documents,
        },
    ))
}

pub async fn laporan_lakip() -> laravel::Result<Page> {
    RegionalDocument::seed_laporan_lakip_if_empty().await?;
    let documents = RegionalDocument::query()
        .filter(
            RegionalDocument::deleted_at.is_null()
                & RegionalDocument::is_published.eq(true)
                & RegionalDocument::category_slug.eq("laporan-lakip"),
        )
        .order_by(RegionalDocument::year.desc())
        .order_by(RegionalDocument::created_at.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "Public/LaporanLakip",
        props! {
            documents,
        },
    ))
}

pub async fn track_download(
    mut regional_document: RegionalDocument,
) -> laravel::Result<Json<serde_json::Value>> {
    if regional_document.deleted_at.is_some() || !regional_document.is_published {
        laravel::abort!(404);
    }

    let next_count = regional_document.downloads_count + 1;
    let file_path = regional_document.file_path.clone();

    update!(regional_document {
        downloads_count: next_count,
    })
    .await?;

    Ok(Json(json!({
        "downloads_count": next_count,
        "file_path": file_path,
    })))
}
