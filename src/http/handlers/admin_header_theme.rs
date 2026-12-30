use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::models::{ActivityLog, SiteSetting, User};
use crate::services::security;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeaderThemeSchedule {
    pub id: String,
    pub theme_key: String,
    pub label: String,
    #[serde(default)]
    pub greeting: String,
    pub start_at: String, // YYYY-MM-DDTHH:MM (WIB)
    pub end_at: String,   // YYYY-MM-DDTHH:MM (WIB)
    #[serde(default = "default_true")]
    pub enabled: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeaderThemeConfig {
    /// "default" | "manual" | "scheduled"
    pub active_mode: String,
    pub manual_theme: String,
    #[serde(default)]
    pub custom_greeting: String,
    #[serde(default = "default_true")]
    pub show_ornaments: bool,
    #[serde(default)]
    pub schedules: Vec<HeaderThemeSchedule>,
}

impl Default for HeaderThemeConfig {
    fn default() -> Self {
        Self {
            active_mode: "default".to_owned(),
            manual_theme: "default".to_owned(),
            custom_greeting: String::new(),
            show_ornaments: true,
            schedules: vec![
                HeaderThemeSchedule {
                    id: "evt-tahun-baru".to_owned(),
                    theme_key: "tahun_baru".to_owned(),
                    label: "Tahun Baru Masehi".to_owned(),
                    greeting: "Selamat Tahun Baru — Semangat Baru Membangun Kabupaten Pringsewu".to_owned(),
                    start_at: "2026-12-31T18:00".to_owned(),
                    end_at: "2027-01-03T23:59".to_owned(),
                    enabled: false,
                },
                HeaderThemeSchedule {
                    id: "evt-imlek".to_owned(),
                    theme_key: "imlek".to_owned(),
                    label: "Tahun Baru Imlek".to_owned(),
                    greeting: "Selamat Tahun Baru Imlek — Gong Xi Fa Cai, Semoga Sejahtera & Harmonis".to_owned(),
                    start_at: "2027-02-05T00:00".to_owned(),
                    end_at: "2027-02-08T23:59".to_owned(),
                    enabled: false,
                },
                HeaderThemeSchedule {
                    id: "evt-idul-fitri".to_owned(),
                    theme_key: "idul_fitri".to_owned(),
                    label: "Hari Raya Idul Fitri".to_owned(),
                    greeting: "Selamat Hari Raya Idul Fitri — Mohon Maaf Lahir & Batin".to_owned(),
                    start_at: "2027-03-09T00:00".to_owned(),
                    end_at: "2027-03-16T23:59".to_owned(),
                    enabled: false,
                },
                HeaderThemeSchedule {
                    id: "evt-hut-pringsewu".to_owned(),
                    theme_key: "hut_pringsewu".to_owned(),
                    label: "HUT Kabupaten Pringsewu (3 April)".to_owned(),
                    greeting: "Dirgahayu Kabupaten Pringsewu — Jejama Secancanan Maju & Berkelanjutan".to_owned(),
                    start_at: "2027-04-01T00:00".to_owned(),
                    end_at: "2027-04-07T23:59".to_owned(),
                    enabled: false,
                },
                HeaderThemeSchedule {
                    id: "evt-kemerdekaan".to_owned(),
                    theme_key: "kemerdekaan".to_owned(),
                    label: "HUT Kemerdekaan RI (17 Agustus)".to_owned(),
                    greeting: "Dirgahayu Republik Indonesia — Bersatu, Berdaulat, Indonesia Maju".to_owned(),
                    start_at: "2027-08-01T00:00".to_owned(),
                    end_at: "2027-08-31T23:59".to_owned(),
                    enabled: false,
                },
                HeaderThemeSchedule {
                    id: "evt-natal".to_owned(),
                    theme_key: "natal".to_owned(),
                    label: "Hari Raya Natal".to_owned(),
                    greeting: "Selamat Hari Raya Natal — Semoga Damai & Sukacita Menyertai Kita Semua".to_owned(),
                    start_at: "2026-12-23T00:00".to_owned(),
                    end_at: "2026-12-27T23:59".to_owned(),
                    enabled: false,
                },
            ],
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ResolvedHeaderTheme {
    pub theme_key: String,
    pub label: String,
    pub greeting: String,
    pub show_ornaments: bool,
    pub source: String, // "default" | "manual" | "scheduled"
    pub active_until: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SaveHeaderThemeInput {
    #[validate(required, min_length(3), max_length(24))]
    pub active_mode: String,
    #[serde(default)]
    pub manual_theme: Option<String>,
    #[serde(default)]
    pub custom_greeting: Option<String>,
    #[serde(default)]
    pub show_ornaments: bool,
    #[serde(default)]
    pub schedules_json: Option<String>,
}

pub fn load_header_theme_config(settings: Option<&SiteSetting>) -> HeaderThemeConfig {
    if let Some(s) = settings
        && let Some(ref raw) = s.header_theme_config_json
        && let Ok(parsed) = serde_json::from_str::<HeaderThemeConfig>(raw)
    {
        return parsed;
    }
    HeaderThemeConfig::default()
}

pub fn resolve_active_header_theme(settings: Option<&SiteSetting>) -> ResolvedHeaderTheme {
    let cfg = load_header_theme_config(settings);

    if cfg.active_mode == "manual" {
        let key = normalize_theme_key(&cfg.manual_theme);
        if key != "default" {
            let greeting = if cfg.custom_greeting.trim().is_empty() {
                default_greeting_for(key).to_owned()
            } else {
                cfg.custom_greeting.clone()
            };
            return ResolvedHeaderTheme {
                theme_key: key.to_owned(),
                label: label_for(key).to_owned(),
                greeting,
                show_ornaments: cfg.show_ornaments,
                source: "manual".to_owned(),
                active_until: None,
            };
        }
    }

    if cfg.active_mode == "scheduled" {
        let now_wib = current_wib_iso();
        for sch in &cfg.schedules {
            if !sch.enabled {
                continue;
            }
            let start = sch.start_at.trim();
            let end = sch.end_at.trim();
            if start.is_empty() || end.is_empty() {
                continue;
            }
            if now_wib.as_str() >= start && now_wib.as_str() <= end {
                let key = normalize_theme_key(&sch.theme_key);
                if key != "default" {
                    let greeting = if sch.greeting.trim().is_empty() {
                        default_greeting_for(key).to_owned()
                    } else {
                        sch.greeting.clone()
                    };
                    return ResolvedHeaderTheme {
                        theme_key: key.to_owned(),
                        label: if sch.label.trim().is_empty() {
                            label_for(key).to_owned()
                        } else {
                            sch.label.clone()
                        },
                        greeting,
                        show_ornaments: cfg.show_ornaments,
                        source: "scheduled".to_owned(),
                        active_until: Some(end.to_owned()),
                    };
                }
            }
        }
    }

    ResolvedHeaderTheme {
        theme_key: "default".to_owned(),
        label: "Standar Resmi BAPPERIDA".to_owned(),
        greeting: String::new(),
        show_ornaments: false,
        source: "default".to_owned(),
        active_until: None,
    }
}

pub async fn edit(Authenticated(_user): Authenticated<User>) -> laravel::Result<Page> {
    let settings = SiteSetting::current_or_seed().await?;
    let config = load_header_theme_config(Some(&settings));
    let resolved = resolve_active_header_theme(Some(&settings));
    let now_wib = current_wib_iso();

    Ok(inertia::render(
        "Admin/HeaderTheme/Index",
        props! {
            config,
            resolved,
            nowWib => now_wib,
        },
    ))
}

pub async fn update_settings(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<SaveHeaderThemeInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();
    let mut settings = SiteSetting::current_or_seed().await?;

    let active_mode = match form.active_mode.trim() {
        "manual" => "manual".to_owned(),
        "scheduled" => "scheduled".to_owned(),
        _ => "default".to_owned(),
    };
    let manual_theme = normalize_theme_key(form.manual_theme.as_deref().unwrap_or("default")).to_owned();
    let custom_greeting = security::strict_sanitize_plain(
        form.custom_greeting.as_deref().unwrap_or(""),
        180,
    );

    let raw_schedules: Vec<HeaderThemeSchedule> =
        serde_json::from_str(form.schedules_json.as_deref().unwrap_or("[]")).unwrap_or_default();

    let mut clean_schedules = Vec::new();
    for (idx, item) in raw_schedules.into_iter().take(24).enumerate() {
        let key = normalize_theme_key(&item.theme_key).to_owned();
        if key == "default" {
            continue;
        }
        let id = {
            let s = security::strict_sanitize_plain(&item.id, 48);
            if s.is_empty() {
                format!("evt-{}", idx + 1)
            } else {
                s
            }
        };
        let label = {
            let s = security::strict_sanitize_plain(&item.label, 100);
            if s.is_empty() {
                label_for(&key).to_owned()
            } else {
                s
            }
        };
        let greeting = security::strict_sanitize_plain(&item.greeting, 180);
        let start_at = security::strict_sanitize_plain(&item.start_at, 20);
        let end_at = security::strict_sanitize_plain(&item.end_at, 20);
        clean_schedules.push(HeaderThemeSchedule {
            id,
            theme_key: key,
            label,
            greeting,
            start_at,
            end_at,
            enabled: item.enabled,
        });
    }

    let cfg = HeaderThemeConfig {
        active_mode: active_mode.clone(),
        manual_theme: manual_theme.clone(),
        custom_greeting,
        show_ornaments: form.show_ornaments,
        schedules: clean_schedules,
    };

    let serialized = serde_json::to_string(&cfg).unwrap_or_else(|_| "{}".to_owned());

    update!(settings {
        header_theme_config_json: Some(serialized),
        updated_by: Some(user.id),
    })
    .await?;

    let ip = Some(request.ip().to_string());
    let ua = request.header("user-agent").map(|s| s.chars().take(500).collect());
    ActivityLog::record(
        "header_theme.updated",
        format!(
            "Memperbarui desain Header & Tema Event (mode: {active_mode}, tema manual: {manual_theme})."
        ),
        Some(user.id),
        ip,
        ua,
        Some(json!({ "active_mode": active_mode, "manual_theme": manual_theme })),
    )
    .await;

    Ok(redirect!(edit).with("status", "Pengaturan Desain Header & Tema Event berhasil disimpan."))
}

fn normalize_theme_key(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "idul_fitri" => "idul_fitri",
        "ramadhan" => "ramadhan",
        "kemerdekaan" => "kemerdekaan",
        "hut_pringsewu" => "hut_pringsewu",
        "natal" => "natal",
        "tahun_baru" => "tahun_baru",
        "imlek" => "imlek",
        _ => "default",
    }
}

fn label_for(key: &str) -> &'static str {
    match key {
        "idul_fitri" => "Hari Raya Idul Fitri",
        "ramadhan" => "Bulan Suci Ramadhan",
        "kemerdekaan" => "HUT Kemerdekaan RI",
        "hut_pringsewu" => "HUT Kabupaten Pringsewu",
        "natal" => "Hari Raya Natal",
        "tahun_baru" => "Tahun Baru Masehi",
        "imlek" => "Tahun Baru Imlek",
        _ => "Standar Resmi BAPPERIDA",
    }
}

fn default_greeting_for(key: &str) -> &'static str {
    match key {
        "idul_fitri" => "Selamat Hari Raya Idul Fitri — Mohon Maaf Lahir & Batin",
        "ramadhan" => "Marhaban Ya Ramadhan — Selamat Menunaikan Ibadah Puasa",
        "kemerdekaan" => "Dirgahayu Republik Indonesia — Bersatu, Berdaulat, Indonesia Maju",
        "hut_pringsewu" => "Dirgahayu Kabupaten Pringsewu — Jejama Secancanan Maju & Berkelanjutan",
        "natal" => "Selamat Hari Raya Natal — Semoga Damai & Kasih Menyertai Kita Semua",
        "tahun_baru" => "Selamat Tahun Baru — Semangat Baru Membangun Kabupaten Pringsewu",
        "imlek" => "Selamat Tahun Baru Imlek — Gong Xi Fa Cai, Semoga Sejahtera & Harmonis",
        _ => "",
    }
}

fn current_wib_iso() -> String {
    let now_ts: laravel::time::Timestamp = laravel::now().into();
    let wib_secs = now_ts.as_second() + 7 * 3600;
    let days = wib_secs.div_euclid(86_400);
    let rem = wib_secs.rem_euclid(86_400);
    let hour = rem / 3600;
    let minute = (rem % 3600) / 60;

    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };

    format!("{year:04}-{m:02}-{d:02}T{hour:02}:{minute:02}")
}
