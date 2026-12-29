use std::path::PathBuf;

use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use rand::Rng;
use serde_json::json;

use crate::models::{ActivityLog, ShortcutMenu, User};

const MAX_ICON_BYTES: u64 = 2 * 1024 * 1024; // 2 MB

#[laravel::input]
#[validate(authenticated)]
pub struct ShortcutInput {
    #[validate(required, min_length(2), max_length(120))]
    pub title: String,
    #[serde(default)]
    pub subtitle: Option<String>,
    #[validate(required, min_length(1), max_length(500))]
    pub link_url: String,
    #[serde(default)]
    pub preset_icon: Option<String>,
    #[serde(default)]
    pub open_in_new_tab: bool,
    #[serde(default)]
    pub sort_order: i32,
    #[serde(default)]
    pub is_active: bool,
    #[validate(image, max_kilobytes(2048))]
    pub icon_file: Option<UploadedFile>,
}

pub async fn index(_user: Authenticated<User>) -> laravel::Result<Page> {
    ShortcutMenu::seed_defaults_if_empty().await?;

    let shortcuts = ShortcutMenu::query()
        .filter(ShortcutMenu::deleted_at.is_null())
        .order_by(ShortcutMenu::sort_order.asc())
        .order_by(ShortcutMenu::created_at.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "Admin/Beranda/Shortcuts",
        props! { shortcuts },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<ShortcutInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();

    let Some(link_url) = sanitize_safe_url(&form.link_url) else {
        invalid!(link_url => "Tautan tujuan harus diawali dengan /, #, https://, atau http://");
    };

    let icon_path = match form.icon_file {
        Some(file) => save_verified_icon(file).await?,
        None => match sanitize_preset_icon(form.preset_icon.as_deref()) {
            Some(path) => path,
            None => {
                invalid!(icon_file => "Silakan pilih ikon dari galeri atau unggah ikon PNG/JPG/WebP (maks 2 MB).")
            }
        },
    };

    let title = sanitize_plain_text(&form.title, 120);
    let created = create!(ShortcutMenu {
        title: title.clone(),
        subtitle: sanitize_optional_text(form.subtitle.as_deref(), 200),
        icon_path: icon_path.clone(),
        link_url,
        open_in_new_tab: form.open_in_new_tab,
        sort_order: form.sort_order.clamp(0, 9999),
        is_active: form.is_active,
        created_by: Some(user.id),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "shortcut.created",
        format!("Menambahkan menu shortcut baru: \"{title}\"."),
        Some(json!({ "id": created.id, "icon_path": icon_path })),
    )
    .await;

    Ok(redirect!(index).with("status", "Menu shortcut berhasil ditambahkan."))
}

pub async fn update_item(
    Authenticated(user): Authenticated<User>,
    mut shortcut_menu: ShortcutMenu,
    req: ValidRequest<ShortcutInput>,
) -> laravel::Result<Redirect> {
    if shortcut_menu.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let (form, request) = req.into_parts();

    let Some(link_url) = sanitize_safe_url(&form.link_url) else {
        invalid!(link_url => "Tautan tujuan harus diawali dengan /, #, https://, atau http://");
    };

    let icon_path = match form.icon_file {
        Some(file) => save_verified_icon(file).await?,
        None => sanitize_preset_icon(form.preset_icon.as_deref())
            .unwrap_or_else(|| shortcut_menu.icon_path.clone()),
    };

    let item_id = shortcut_menu.id;
    let title = sanitize_plain_text(&form.title, 120);

    update!(shortcut_menu {
        title: title.clone(),
        subtitle: sanitize_optional_text(form.subtitle.as_deref(), 200),
        icon_path: icon_path.clone(),
        link_url,
        open_in_new_tab: form.open_in_new_tab,
        sort_order: form.sort_order.clamp(0, 9999),
        is_active: form.is_active,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "shortcut.updated",
        format!("Memperbarui menu shortcut: \"{title}\"."),
        Some(json!({ "id": item_id, "icon_path": icon_path })),
    )
    .await;

    Ok(redirect!(index).with("status", "Menu shortcut berhasil diperbarui."))
}

pub async fn toggle(
    Authenticated(user): Authenticated<User>,
    mut shortcut_menu: ShortcutMenu,
    request: Request,
) -> laravel::Result<Redirect> {
    if shortcut_menu.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let next_state = !shortcut_menu.is_active;
    let item_id = shortcut_menu.id;
    let title = shortcut_menu.title.clone();

    update!(shortcut_menu {
        is_active: next_state,
        updated_by: Some(user.id),
    })
    .await?;

    let status_label = if next_state { "diaktifkan" } else { "dinonaktifkan" };
    record_log(
        &request,
        &user,
        "shortcut.toggled",
        format!("Menu shortcut \"{title}\" {status_label}."),
        Some(json!({ "id": item_id, "is_active": next_state })),
    )
    .await;

    Ok(redirect!(index).with("status", format!("Menu shortcut berhasil {status_label}.")))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut shortcut_menu: ShortcutMenu,
    request: Request,
) -> laravel::Result<Redirect> {
    if shortcut_menu.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let item_id = shortcut_menu.id;
    let title = shortcut_menu.title.clone();

    // Soft delete sesuai standar Audit IT ISO
    update!(shortcut_menu {
        is_active: false,
        deleted_at: Some(laravel::now()),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "shortcut.deleted",
        format!("Menghapus (soft-delete) menu shortcut: \"{title}\"."),
        Some(json!({ "id": item_id })),
    )
    .await;

    Ok(redirect!(index).with("status", "Menu shortcut berhasil dihapus."))
}

async fn save_verified_icon(file: UploadedFile) -> laravel::Result<String> {
    if file.size() == 0 || file.size() > MAX_ICON_BYTES {
        invalid!(icon_file => "Ukuran ikon tidak boleh kosong dan maksimal 2 MB.");
    }

    let bytes = file.bytes().await?;
    let Some(ext) = detect_safe_image_extension(&bytes) else {
        invalid!(icon_file => "Format file tidak didukung. Hanya gambar PNG, JPG, atau WebP asli.");
    };

    if let Some(mime) = file.content_type()
        && !matches!(mime, "image/png" | "image/jpeg" | "image/webp")
    {
        invalid!(icon_file => "Tipe konten ikon tidak valid (hanya PNG, JPG, WebP).");
    }

    let random_hex = generate_random_hex();
    let filename = format!("icon_{random_hex}.{ext}");
    let dir = PathBuf::from("public").join("uploads").join("shortcuts");
    tokio::fs::create_dir_all(&dir).await?;
    tokio::fs::write(dir.join(&filename), &bytes).await?;

    Ok(format!("/uploads/shortcuts/{filename}"))
}

fn generate_random_hex() -> String {
    let mut rng = rand::rng();
    let random_bytes: [u8; 16] = rng.random();
    random_bytes.iter().map(|b| format!("{b:02x}")).collect()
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

fn sanitize_preset_icon(raw: Option<&str>) -> Option<String> {
    let trimmed = raw?.trim();
    if trimmed.is_empty() || trimmed.contains("..") {
        return None;
    }
    if (trimmed.starts_with("/images/shortcuts/") || trimmed.starts_with("/uploads/shortcuts/"))
        && (trimmed.ends_with(".png") || trimmed.ends_with(".jpg") || trimmed.ends_with(".webp"))
    {
        Some(trimmed.to_owned())
    } else {
        None
    }
}

fn sanitize_plain_text(raw: &str, max_len: usize) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut in_tag = false;
    for ch in raw.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag && !ch.is_control() => out.push(ch),
            _ if !in_tag && (ch == '\n' || ch == '\r' || ch == '\t') => out.push(' '),
            _ => {}
        }
    }
    out.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(max_len)
        .collect()
}

fn sanitize_optional_text(raw: Option<&str>, max_len: usize) -> Option<String> {
    let cleaned = sanitize_plain_text(raw?, max_len);
    if cleaned.is_empty() {
        None
    } else {
        Some(cleaned)
    }
}

fn sanitize_safe_url(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 500 {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("https://")
        || lower.starts_with("http://")
        || trimmed.starts_with('#')
        || (trimmed.starts_with('/') && !trimmed.starts_with("//"))
    {
        Some(trimmed.to_owned())
    } else {
        None
    }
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
