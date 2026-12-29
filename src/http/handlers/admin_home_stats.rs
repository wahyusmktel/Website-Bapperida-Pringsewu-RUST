use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::models::{ActivityLog, SiteSetting, User};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HomeStatsConfig {
    pub section_enabled: bool,
    pub eyebrow: String,
    pub title: String,
    pub subtitle: String,
    pub show_capaian_trend: bool,
    pub show_poverty_trend: bool,
    pub show_stunting_trend: bool,
    pub show_poverty_map: bool,
}

impl Default for HomeStatsConfig {
    fn default() -> Self {
        Self {
            section_enabled: true,
            eyebrow: "Data & Statistik Pembangunan Daerah".to_owned(),
            title: "Grafik Capaian & Peta Statistik Kabupaten Pringsewu".to_owned(),
            subtitle: "Visualisasi data strategis yang tersinkron langsung dari modul Capaian Pembangunan, Penanggulangan Kemiskinan, Percepatan Stunting, dan WebGIS Kabupaten Pringsewu.".to_owned(),
            show_capaian_trend: true,
            show_poverty_trend: true,
            show_stunting_trend: true,
            show_poverty_map: true,
        }
    }
}

pub fn load_home_stats_config(settings: Option<&SiteSetting>) -> HomeStatsConfig {
    settings
        .and_then(|s| s.home_stats_config_json.as_deref())
        .and_then(|raw| serde_json::from_str::<HomeStatsConfig>(raw).ok())
        .unwrap_or_default()
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateHomeStatsInput {
    #[serde(default)]
    pub section_enabled: bool,
    #[serde(default)]
    pub eyebrow: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub subtitle: String,
    #[serde(default)]
    pub show_capaian_trend: bool,
    #[serde(default)]
    pub show_poverty_trend: bool,
    #[serde(default)]
    pub show_stunting_trend: bool,
    #[serde(default)]
    pub show_poverty_map: bool,
}

pub async fn edit() -> laravel::Result<Page> {
    let settings = SiteSetting::current_or_seed().await?;
    let config = load_home_stats_config(Some(&settings));

    Ok(inertia::render(
        "Admin/Beranda/Statistik",
        props! {
            config,
        },
    ))
}

pub async fn update_settings(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<UpdateHomeStatsInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();
    let mut settings = SiteSetting::current_or_seed().await?;
    let def = HomeStatsConfig::default();

    let cfg = HomeStatsConfig {
        section_enabled: form.section_enabled,
        eyebrow: or_default(&form.eyebrow, 100, &def.eyebrow),
        title: or_default(&form.title, 160, &def.title),
        subtitle: or_default(&form.subtitle, 400, &def.subtitle),
        show_capaian_trend: form.show_capaian_trend,
        show_poverty_trend: form.show_poverty_trend,
        show_stunting_trend: form.show_stunting_trend,
        show_poverty_map: form.show_poverty_map,
    };

    let serialized = serde_json::to_string(&cfg).unwrap_or_default();

    update!(settings {
        home_stats_config_json: Some(serialized),
        updated_by: Some(user.id),
    })
    .await?;

    let ip = Some(request.ip().to_string());
    let ua = request.header("user-agent").map(|s| s.chars().take(500).collect());
    ActivityLog::record(
        "home_stats.updated",
        format!(
            "Memperbarui tampilan Grafik Statistik Beranda (Aktif: {}, Capaian: {}, Kemiskinan: {}, Stunting: {}, Peta: {}).",
            cfg.section_enabled,
            cfg.show_capaian_trend,
            cfg.show_poverty_trend,
            cfg.show_stunting_trend,
            cfg.show_poverty_map
        ),
        Some(user.id),
        ip,
        ua,
        Some(json!(cfg)),
    )
    .await;

    Ok(redirect!(edit).with("status", "Pengaturan Grafik Statistik Beranda berhasil disimpan."))
}

fn or_default(raw: &str, max_len: usize, fallback: &str) -> String {
    let s: String = raw
        .chars()
        .filter(|c| !matches!(c, '<' | '>' | '\0') && !c.is_control())
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(max_len)
        .collect();
    if s.is_empty() {
        fallback.to_owned()
    } else {
        s
    }
}
