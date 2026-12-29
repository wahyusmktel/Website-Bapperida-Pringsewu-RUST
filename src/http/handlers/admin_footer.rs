use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::models::{ActivityLog, ContactSetting, SiteSetting, User};

#[laravel::input]
#[derive(Debug, Clone, Serialize)]
pub struct FooterLinkItem {
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub is_external: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FooterConfig {
    pub brand_title: String,
    pub brand_subtitle: String,
    pub description: String,
    pub address: String,
    pub phone: String,
    pub email: String,
    pub instagram_label: String,
    pub instagram_url: String,
    pub youtube_label: String,
    pub youtube_url: String,
    pub copyright_text: String,
    pub service_links: Vec<FooterLinkItem>,
    pub portal_links: Vec<FooterLinkItem>,
}

impl Default for FooterConfig {
    fn default() -> Self {
        Self {
            brand_title: "BAPPERIDA".to_owned(),
            brand_subtitle: "Kabupaten Pringsewu".to_owned(),
            description: "Badan Perencanaan Pembangunan, Riset dan Inovasi Daerah Kabupaten Pringsewu bertugas merumuskan kebijakan teknis perencanaan pembangunan makro, riset terpadu, dan penguatan ekosistem inovasi daerah.".to_owned(),
            address: "Jl. Dr. Sugiri Syarief, MPH, Komplek Perkantoran Pemkab, Kode Pos 35373, Pringsewu - Lampung".to_owned(),
            phone: "0729 - 7081363".to_owned(),
            email: "bapperida@pringsewukab.go.id".to_owned(),
            instagram_label: "@bapperidapsw".to_owned(),
            instagram_url: "https://www.instagram.com/bapperidapsw".to_owned(),
            youtube_label: "swarabapperida".to_owned(),
            youtube_url: "https://www.youtube.com/@swarabapperida".to_owned(),
            copyright_text: "© 2026 BAPPERIDA Kabupaten Pringsewu. Hak Cipta Dilindungi Undang-Undang.".to_owned(),
            service_links: vec![
                FooterLinkItem {
                    label: "Dokumen Perencanaan (RKPD/RPJMD)".to_owned(),
                    url: "/dokumen/perencanaan".to_owned(),
                    is_external: false,
                },
                FooterLinkItem {
                    label: "Pengajuan Data & Informasi Publik".to_owned(),
                    url: "/pengajuan-data".to_owned(),
                    is_external: false,
                },
                FooterLinkItem {
                    label: "Survei Kepuasan Masyarakat (IKM)".to_owned(),
                    url: "/ikm".to_owned(),
                    is_external: false,
                },
                FooterLinkItem {
                    label: "Audit Kelayakan SPPG (MBG)".to_owned(),
                    url: "/audit-sppg".to_owned(),
                    is_external: false,
                },
                FooterLinkItem {
                    label: "Pengaduan SPAN-LAPOR!".to_owned(),
                    url: "https://lapor.go.id/".to_owned(),
                    is_external: true,
                },
            ],
            portal_links: vec![
                FooterLinkItem {
                    label: "Pemkab Pringsewu".to_owned(),
                    url: "https://www.pringsewukab.go.id/".to_owned(),
                    is_external: true,
                },
                FooterLinkItem {
                    label: "Satu Data Pringsewu".to_owned(),
                    url: "https://satudata.pringsewukab.go.id/".to_owned(),
                    is_external: true,
                },
                FooterLinkItem {
                    label: "LPSE Pengadaan".to_owned(),
                    url: "https://lpse.pringsewukab.go.id/".to_owned(),
                    is_external: true,
                },
                FooterLinkItem {
                    label: "ePajak Pringsewu".to_owned(),
                    url: "https://epajak.pringsewukab.go.id/".to_owned(),
                    is_external: true,
                },
            ],
        }
    }
}

pub fn load_footer_config(
    settings: Option<&SiteSetting>,
    contact: Option<&ContactSetting>,
) -> FooterConfig {
    let mut cfg = settings
        .and_then(|s| s.footer_config_json.as_deref())
        .and_then(|raw| serde_json::from_str::<FooterConfig>(raw).ok())
        .unwrap_or_default();

    // Single Source of Truth: selalu sinkron dari Pusat Kontak & Media Sosial
    if let Some(c) = contact {
        if !c.office_address.trim().is_empty() {
            cfg.address = c
                .office_address
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .collect::<Vec<_>>()
                .join(", ");
        }
        if !c.office_phone.trim().is_empty() {
            cfg.phone = c.office_phone.clone();
        }
        if !c.office_email.trim().is_empty() {
            cfg.email = c.office_email.clone();
        }
        if !c.instagram_handle.trim().is_empty() {
            cfg.instagram_label = c.instagram_handle.clone();
        }
        if !c.instagram_url.trim().is_empty() {
            cfg.instagram_url = c.instagram_url.clone();
        }
        if !c.youtube_handle.trim().is_empty() {
            cfg.youtube_label = c.youtube_handle.clone();
        }
        if !c.youtube_url.trim().is_empty() {
            cfg.youtube_url = c.youtube_url.clone();
        }
    } else if let Some(s) = settings {
        if let Some(p) = &s.office_phone {
            if !p.trim().is_empty() {
                cfg.phone = p.clone();
            }
        }
        if let Some(e) = &s.office_email {
            if !e.trim().is_empty() {
                cfg.email = e.clone();
            }
        }
        if let Some(ig) = &s.instagram_url {
            if !ig.trim().is_empty() {
                cfg.instagram_url = ig.clone();
            }
        }
        if let Some(yt) = &s.youtube_url {
            if !yt.trim().is_empty() {
                cfg.youtube_url = yt.clone();
            }
        }
    }

    cfg
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateFooterInput {
    #[validate(required, min_length(2), max_length(80))]
    pub brand_title: String,
    #[validate(required, min_length(2), max_length(100))]
    pub brand_subtitle: String,
    #[validate(required, min_length(10), max_length(600))]
    pub description: String,
    #[serde(default)]
    pub address: String,
    #[serde(default)]
    pub phone: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub instagram_label: String,
    #[serde(default)]
    pub instagram_url: String,
    #[serde(default)]
    pub youtube_label: String,
    #[serde(default)]
    pub youtube_url: String,
    #[serde(default)]
    pub copyright_text: String,
    #[serde(default)]
    pub service_links: Vec<FooterLinkItem>,
    #[serde(default)]
    pub portal_links: Vec<FooterLinkItem>,
}

pub async fn edit() -> laravel::Result<Page> {
    let settings = SiteSetting::current_or_seed().await?;
    let contact = ContactSetting::current_or_seed().await?;
    let footer = load_footer_config(Some(&settings), Some(&contact));

    Ok(inertia::render(
        "Admin/Beranda/Footer",
        props! {
            footer,
        },
    ))
}

pub async fn update_settings(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<UpdateFooterInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();
    let mut settings = SiteSetting::current_or_seed().await?;
    let def = FooterConfig::default();

    let service_links = sanitize_links(form.service_links, &def.service_links);
    let portal_links = sanitize_links(form.portal_links, &def.portal_links);

    let cfg = FooterConfig {
        brand_title: or_default(&form.brand_title, 80, &def.brand_title),
        brand_subtitle: or_default(&form.brand_subtitle, 100, &def.brand_subtitle),
        description: or_default(&form.description, 600, &def.description),
        address: or_default(&form.address, 260, &def.address),
        phone: sanitize(&form.phone, 60),
        email: sanitize(&form.email, 120),
        instagram_label: sanitize(&form.instagram_label, 80),
        instagram_url: safe_url(&form.instagram_url, &def.instagram_url),
        youtube_label: sanitize(&form.youtube_label, 80),
        youtube_url: safe_url(&form.youtube_url, &def.youtube_url),
        copyright_text: or_default(&form.copyright_text, 180, &def.copyright_text),
        service_links,
        portal_links,
    };

    let serialized = serde_json::to_string(&cfg).unwrap_or_default();

    update!(settings {
        footer_config_json: Some(serialized),
        updated_by: Some(user.id),
    })
    .await?;

    let ip = Some(request.ip().to_string());
    let ua = request.header("user-agent").map(|s| {
        let st = s.to_owned();
        if st.len() > 500 { st[..500].to_owned() } else { st }
    });
    ActivityLog::record(
        "footer_config.updated",
        "Memperbarui konten & tautan Footer Website melalui CMS.".to_owned(),
        Some(user.id),
        ip,
        ua,
        Some(json!({
            "service_links_count": cfg.service_links.len(),
            "portal_links_count": cfg.portal_links.len(),
        })),
    )
    .await;

    Ok(redirect!(edit).with("status", "Pengaturan Footer Website berhasil disimpan."))
}

fn sanitize_links(raw: Vec<FooterLinkItem>, fallback: &[FooterLinkItem]) -> Vec<FooterLinkItem> {
    let mut out = Vec::new();
    for item in raw.into_iter().take(12) {
        let label = sanitize(&item.label, 90);
        if label.is_empty() {
            continue;
        }
        let url = safe_url(&item.url, "/");
        let is_external = item.is_external || url.starts_with("http://") || url.starts_with("https://");
        out.push(FooterLinkItem {
            label,
            url,
            is_external,
        });
    }
    if out.is_empty() {
        fallback.to_vec()
    } else {
        out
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
