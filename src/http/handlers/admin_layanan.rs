use std::path::PathBuf;

use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use rand::Rng;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::models::{ActivityLog, SiteSetting, User};

const MAX_ICON_BYTES: u64 = 2 * 1024 * 1024;

#[laravel::input]
#[derive(Debug, Clone, Serialize)]
pub struct ServiceWidgetItem {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub theme: String,
    #[serde(default)]
    pub badge: String,
    #[serde(default)]
    pub brand_title: String,
    #[serde(default)]
    pub brand_subtitle: String,
    #[serde(default)]
    pub icon_path: String,
    #[serde(default)]
    pub icon_full_logo: bool,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub point_1: String,
    #[serde(default)]
    pub point_2: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub url_label: String,
    #[serde(default)]
    pub button_label: String,
    #[serde(default)]
    pub is_external: bool,
    #[serde(default)]
    pub show_live_ikm_score: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServicePageConfig {
    pub eyebrow: String,
    pub title: String,
    pub description: String,
    pub items: Vec<ServiceWidgetItem>,
}

impl Default for ServicePageConfig {
    fn default() -> Self {
        Self {
            eyebrow: "Layanan Publik BAPPERIDA Kabupaten Pringsewu".to_owned(),
            title: "Layanan Pengaduan & Survei Kepuasan Masyarakat".to_owned(),
            description: "Sampaikan aspirasi, pengaduan layanan, serta berikan penilaian mutu pelayanan BAPPERIDA Kabupaten Pringsewu melalui kanal resmi di bawah ini.".to_owned(),
            items: vec![
                ServiceWidgetItem {
                    id: "span-lapor".to_owned(),
                    enabled: true,
                    theme: "rose".to_owned(),
                    badge: "Kanal Pengaduan Nasional".to_owned(),
                    brand_title: String::new(),
                    brand_subtitle: String::new(),
                    icon_path: "/images/layanan/logo-span-lapor.png".to_owned(),
                    icon_full_logo: true,
                    title: "Pengaduan SP4N-LAPOR!".to_owned(),
                    description: "Layanan Aspirasi dan Pengaduan Online Rakyat terintegrasi nasional bersama Kementerian PANRB, Kantor Staf Presiden, dan Ombudsman RI untuk menindaklanjuti laporan masyarakat secara transparan.".to_owned(),
                    point_1: "Identitas pelapor dilindungi (fitur Anonim & Rahasia)".to_owned(),
                    point_2: "Pantau progres tindak lanjut laporan secara real-time".to_owned(),
                    url: "https://lapor.go.id/".to_owned(),
                    url_label: "lapor.go.id".to_owned(),
                    button_label: "Sampaikan Pengaduan".to_owned(),
                    is_external: true,
                    show_live_ikm_score: false,
                },
                ServiceWidgetItem {
                    id: "survei-ikm".to_owned(),
                    enabled: true,
                    theme: "emerald".to_owned(),
                    badge: "Indeks Kepuasan Masyarakat".to_owned(),
                    brand_title: "IKM".to_owned(),
                    brand_subtitle: "BAPPERIDA Pringsewu".to_owned(),
                    icon_path: "/images/shortcuts/09-ikm.png".to_owned(),
                    icon_full_logo: false,
                    title: "Survei Kepuasan Masyarakat (IKM)".to_owned(),
                    description: "Berikan penilaian objektif terhadap 9 unsur pelayanan publik BAPPERIDA Kabupaten Pringsewu berdasarkan PermenPAN-RB Nomor 14 Tahun 2017 sebagai bahan evaluasi peningkatan mutu layanan.".to_owned(),
                    point_1: String::new(),
                    point_2: String::new(),
                    url: "/ikm".to_owned(),
                    url_label: "/ikm".to_owned(),
                    button_label: "Isi Survei IKM".to_owned(),
                    is_external: false,
                    show_live_ikm_score: true,
                },
            ],
        }
    }
}

pub fn load_service_page_config(settings: &SiteSetting) -> ServicePageConfig {
    settings
        .service_page_config_json
        .as_deref()
        .and_then(|raw| serde_json::from_str::<ServicePageConfig>(raw).ok())
        .filter(|cfg| !cfg.items.is_empty())
        .unwrap_or_default()
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateServicePageInput {
    #[validate(required, min_length(3), max_length(140))]
    pub eyebrow: String,
    #[validate(required, min_length(3), max_length(180))]
    pub title: String,
    #[validate(required, min_length(5), max_length(600))]
    pub description: String,
    #[serde(default)]
    pub items: Vec<ServiceWidgetItem>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UploadServiceIconInput {
    #[validate(required, image, max_kilobytes(2048))]
    pub icon_file: UploadedFile,
}

pub async fn edit() -> laravel::Result<Page> {
    let settings = SiteSetting::current_or_seed().await?;
    let config = load_service_page_config(&settings);

    Ok(inertia::render(
        "Admin/Layanan/Index",
        props! {
            config,
        },
    ))
}

pub async fn update_settings(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<UpdateServicePageInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();
    let mut settings = SiteSetting::current_or_seed().await?;
    let def = ServicePageConfig::default();

    let mut clean_items: Vec<ServiceWidgetItem> = Vec::new();
    for (idx, item) in form.items.into_iter().take(24).enumerate() {
        let title = sanitize(&item.title, 140);
        if title.is_empty() {
            continue;
        }
        let id = {
            let s = sanitize(&item.id, 60);
            if s.is_empty() {
                format!("layanan-{}-{}", idx + 1, &generate_random_hex()[..6])
            } else {
                s
            }
        };
        let theme = match item.theme.trim().to_ascii_lowercase().as_str() {
            "rose" => "rose".to_owned(),
            "blue" => "blue".to_owned(),
            "amber" => "amber".to_owned(),
            _ => "emerald".to_owned(),
        };
        let url = safe_url(&item.url, "/layanan");
        let is_external = item.is_external || url.starts_with("http://") || url.starts_with("https://");
        let icon_path = safe_icon_path(&item.icon_path);

        clean_items.push(ServiceWidgetItem {
            id,
            enabled: item.enabled,
            theme,
            badge: or_default(&item.badge, 80, "Layanan Publik"),
            brand_title: sanitize(&item.brand_title, 40),
            brand_subtitle: sanitize(&item.brand_subtitle, 80),
            icon_path,
            icon_full_logo: item.icon_full_logo,
            title,
            description: sanitize(&item.description, 600),
            point_1: sanitize(&item.point_1, 180),
            point_2: sanitize(&item.point_2, 180),
            url: url.clone(),
            url_label: or_default(&item.url_label, 80, &url),
            button_label: or_default(&item.button_label, 60, "Buka Layanan"),
            is_external,
            show_live_ikm_score: item.show_live_ikm_score,
        });
    }

    if clean_items.is_empty() {
        clean_items = def.items;
    }

    let total_count = clean_items.len();
    let cfg = ServicePageConfig {
        eyebrow: or_default(&form.eyebrow, 140, &def.eyebrow),
        title: or_default(&form.title, 180, &def.title),
        description: or_default(&form.description, 600, &def.description),
        items: clean_items,
    };

    let serialized = serde_json::to_string(&cfg).unwrap_or_default();

    update!(settings {
        service_page_config_json: Some(serialized),
        updated_by: Some(user.id),
    })
    .await?;

    let ip = Some(request.ip().to_string());
    let ua = request.header("user-agent").map(|s| {
        let st = s.to_owned();
        if st.len() > 500 { st[..500].to_owned() } else { st }
    });
    ActivityLog::record(
        "service_page.updated",
        format!(
            "Memperbarui Halaman Layanan (/layanan) dengan {total_count} widget layanan."
        ),
        Some(user.id),
        ip,
        ua,
        Some(json!({ "total_widgets": total_count })),
    )
    .await;

    Ok(redirect!(edit).with("status", "Daftar & pengaturan Halaman Layanan berhasil disimpan."))
}

pub async fn upload_icon(
    Authenticated(_user): Authenticated<User>,
    req: ValidRequest<UploadServiceIconInput>,
) -> laravel::Result<Json<serde_json::Value>> {
    let (form, _request) = req.into_parts();
    let file = form.icon_file;

    if file.size() == 0 || file.size() > MAX_ICON_BYTES {
        invalid!(icon_file => "Ukuran ikon layanan maksimal 2 MB.");
    }
    let bytes = file.bytes().await?;
    let Some(ext) = detect_safe_image_extension(&bytes) else {
        invalid!(icon_file => "Format gambar tidak valid. Gunakan PNG, JPG, atau WebP asli.");
    };

    let filename = format!("layanan_icon_{}.{ext}", generate_random_hex());
    let dir = PathBuf::from("public").join("uploads").join("layanan");
    tokio::fs::create_dir_all(&dir).await?;
    tokio::fs::write(dir.join(&filename), &bytes).await?;

    Ok(Json(json!({
        "icon_path": format!("/uploads/layanan/{filename}"),
    })))
}

fn generate_random_hex() -> String {
    let mut rng = rand::rng();
    let bytes: [u8; 12] = rng.random();
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn detect_safe_image_extension(bytes: &[u8]) -> Option<&'static str> {
    if bytes.len() >= 8 && bytes[..8] == [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A] {
        return Some("png");
    }
    if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
        return Some("jpg");
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some("webp");
    }
    None
}

fn safe_icon_path(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.starts_with("/images/") || trimmed.starts_with("/uploads/") {
        trimmed.chars().take(260).collect()
    } else {
        "/images/logo_pringsewu.png".to_owned()
    }
}

fn safe_url(raw: &str, fallback: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.starts_with("https://") || trimmed.starts_with("http://") || trimmed.starts_with('/') {
        trimmed.chars().take(300).collect()
    } else {
        fallback.to_owned()
    }
}

fn or_default(raw: &str, max_len: usize, fallback: &str) -> String {
    let s = sanitize(raw, max_len);
    if s.is_empty() {
        fallback.to_owned()
    } else {
        s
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
