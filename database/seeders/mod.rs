use laravel::db::seeder;
use laravel::model::{create, update};

use crate::models::{
    Agenda, DevelopmentAchievement, GisDistrict, HeroSlide, NationalPriority, NewsArticle,
    NewsComment, RegionalPotential, RegionalPriority, RunningText, ShortcutMenu, SiteSetting, User,
};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let existing = User::query()
        .filter(User::email.eq("admin@bapperida.pringsewukab.go.id"))
        .first()
        .await?;

    if existing.is_none() {
        create!(User {
            name: "Super Administrator BAPPERIDA",
            email: "admin@bapperida.pringsewukab.go.id",
            email_verified_at: laravel::now(),
            password: "PasswordBapperida2026!",
            role: "super_admin",
            is_active: true,
        })
        .await?;
    }

    let _ = SiteSetting::current_or_seed().await?;
    RunningText::seed_defaults_if_empty().await?;
    HeroSlide::seed_defaults_if_empty().await?;
    ShortcutMenu::seed_defaults_if_empty().await?;
    if let Some(mut capaian_sc) = ShortcutMenu::query()
        .filter(ShortcutMenu::title.eq("Capaian Pembangunan") & ShortcutMenu::deleted_at.is_null())
        .first()
        .await?
    {
        if capaian_sc.link_url != "/capaian-pembangunan" {
            update!(capaian_sc {
                link_url: "/capaian-pembangunan",
            })
            .await?;
        }
    }
    for sc_title in ["GIS", "GIS Spasial"] {
        if let Some(mut gis_sc) = ShortcutMenu::query()
            .filter(ShortcutMenu::title.eq(sc_title) & ShortcutMenu::deleted_at.is_null())
            .first()
            .await?
        {
            if gis_sc.link_url != "/gis" {
                update!(gis_sc {
                    link_url: "/gis",
                })
                .await?;
            }
        }
    }
    if let Some(mut pd_sc) = ShortcutMenu::query()
        .filter(ShortcutMenu::title.eq("Prioritas Daerah") & ShortcutMenu::deleted_at.is_null())
        .first()
        .await?
    {
        if pd_sc.link_url != "/prioritas-daerah" {
            update!(pd_sc {
                link_url: "/prioritas-daerah",
            })
            .await?;
        }
    }
    if let Some(mut pn_sc) = ShortcutMenu::query()
        .filter(ShortcutMenu::title.eq("Prioritas Nasional") & ShortcutMenu::deleted_at.is_null())
        .first()
        .await?
    {
        if pn_sc.link_url != "/prioritas-nasional" {
            update!(pn_sc {
                link_url: "/prioritas-nasional",
            })
            .await?;
        }
    }
    if let Some(mut pot_sc) = ShortcutMenu::query()
        .filter(ShortcutMenu::title.eq("Potensi Daerah") & ShortcutMenu::deleted_at.is_null())
        .first()
        .await?
    {
        if pot_sc.link_url != "/potensi-daerah" {
            update!(pot_sc {
                link_url: "/potensi-daerah",
            })
            .await?;
        }
    }
    NewsArticle::seed_defaults_if_empty().await?;
    NewsComment::seed_defaults_if_empty().await?;
    Agenda::seed_defaults_if_empty().await?;
    DevelopmentAchievement::seed_defaults_if_empty().await?;
    GisDistrict::seed_defaults_if_empty().await?;
    RegionalPriority::seed_defaults_if_empty().await?;
    NationalPriority::seed_defaults_if_empty().await?;
    RegionalPotential::seed_defaults_if_empty().await?;
    for (code, img) in [
        ("PR-01", "https://images.unsplash.com/photo-1576091160550-2173dba999ef?auto=format&fit=crop&w=1000&q=80"),
        ("PR-02", "https://images.unsplash.com/photo-1500937386664-56d1dfef3854?auto=format&fit=crop&w=1000&q=80"),
        ("PR-03", "/images/hero/hero_way_sekampung.jpg"),
        ("PR-04", "/images/hero/hero_welcome_arch.jpg"),
    ] {
        if let Some(mut item) = RegionalPriority::query()
            .filter(RegionalPriority::code.eq(code) & RegionalPriority::deleted_at.is_null())
            .first()
            .await?
        {
            if item.image_path.is_none() {
                update!(item {
                    image_path: Some(img.to_owned()),
                })
                .await?;
            }
        }
    }

    Ok(())
}
