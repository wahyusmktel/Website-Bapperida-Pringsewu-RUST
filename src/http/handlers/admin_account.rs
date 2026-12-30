use std::path::PathBuf;

use laravel::auth::{Auth, Authenticated};
use laravel::hash::Password;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use rand::Rng;
use serde_json::json;

use crate::models::{ActivityLog, User};
use crate::services::security;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfileInput {
    #[validate(required, min_length(3), max_length(150))]
    pub name: String,
    #[serde(default)]
    pub phone: String,
    #[serde(default)]
    pub position_title: String,
    #[serde(default)]
    pub bio: String,
    pub avatar_file: Option<UploadedFile>,
    pub cover_file: Option<UploadedFile>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfileMediaInput {
    pub avatar_file: Option<UploadedFile>,
    pub cover_file: Option<UploadedFile>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePasswordInput {
    #[validate(required)]
    pub current_password: Password,
    #[validate(required, min_length(8), max_length(100))]
    pub new_password: String,
    #[validate(required, min_length(8), max_length(100))]
    pub new_password_confirmation: String,
}

pub async fn show_profile(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let recent_logs = ActivityLog::query()
        .filter(ActivityLog::user_id.eq(user.id))
        .order_by(ActivityLog::created_at.desc())
        .limit(10)
        .get()
        .await
        .unwrap_or_default();

    Ok(inertia::render(
        "Admin/Account/Profile",
        props! {
            profile => user,
            recentLogs => recent_logs,
        },
    ))
}

pub async fn update_profile(
    Authenticated(mut user): Authenticated<User>,
    req: ValidRequest<UpdateProfileInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();

    for val in [
        form.name.as_str(),
        form.phone.as_str(),
        form.position_title.as_str(),
        form.bio.as_str(),
    ] {
        if let Some(attack) = security::detect_malicious_payload(val) {
            security::record_blocked_attack(&request, "account_profile_update", attack, val).await;
            invalid!(name => "Input profil ditolak karena mengandung pola skrip berbahaya.");
        }
    }

    let mut avatar_path = user.avatar_path.clone();
    if let Some(file) = form.avatar_file
        && file.size() > 0
    {
        if file.size() > 2 * 1024 * 1024 {
            invalid!(avatar_file => "Ukuran foto profil maksimal 2 MB.");
        }
        let bytes = file.bytes().await?;
        let Some(ext) = detect_safe_image_ext(&bytes) else {
            invalid!(avatar_file => "Format foto profil tidak valid. Gunakan JPG, PNG, atau WebP.");
        };
        let filename = format!("avatar_{}.{ext}", random_hex());
        let dir = PathBuf::from("public").join("uploads").join("profiles");
        tokio::fs::create_dir_all(&dir).await?;
        tokio::fs::write(dir.join(&filename), &bytes).await?;
        avatar_path = Some(format!("/uploads/profiles/{filename}"));
    }

    let mut cover_path = user.cover_path.clone();
    if let Some(file) = form.cover_file
        && file.size() > 0
    {
        if file.size() > 4 * 1024 * 1024 {
            invalid!(cover_file => "Ukuran foto sampul maksimal 4 MB.");
        }
        let bytes = file.bytes().await?;
        let Some(ext) = detect_safe_image_ext(&bytes) else {
            invalid!(cover_file => "Format foto sampul tidak valid. Gunakan JPG, PNG, atau WebP.");
        };
        let filename = format!("cover_{}.{ext}", random_hex());
        let dir = PathBuf::from("public").join("uploads").join("profiles");
        tokio::fs::create_dir_all(&dir).await?;
        tokio::fs::write(dir.join(&filename), &bytes).await?;
        cover_path = Some(format!("/uploads/profiles/{filename}"));
    }

    let clean_name = security::strict_sanitize_plain(&form.name, 150);
    let clean_phone: String = form
        .phone
        .chars()
        .filter(|c| c.is_ascii_digit() || matches!(c, '+' | '-' | ' '))
        .take(30)
        .collect();
    let clean_pos = security::strict_sanitize_plain(&form.position_title, 140);
    let clean_bio = security::strict_sanitize_multiline(&form.bio, 500);
    let uid = user.id;

    update!(user {
        name: clean_name.clone(),
        phone: non_empty(&clean_phone),
        position_title: non_empty(&clean_pos),
        bio: non_empty(&clean_bio),
        avatar_path,
        cover_path,
        updated_by: Some(uid),
    })
    .await?;

    let ip = Some(request.ip().to_string());
    let ua = request.header("user-agent").map(|s| s.chars().take(500).collect());
    ActivityLog::record(
        "account.profile_updated",
        format!("Pengguna \"{clean_name}\" memperbarui data profil & foto akun."),
        Some(uid),
        ip,
        ua,
        None,
    )
    .await;

    Ok(redirect!(show_profile).with("status", "Profil & foto akun berhasil diperbarui."))
}

/// Auto-save khusus Foto Profil & Foto Sampul (tanpa perlu menekan tombol Simpan Profil)
pub async fn update_media(
    Authenticated(mut user): Authenticated<User>,
    req: ValidRequest<UpdateProfileMediaInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();
    let mut avatar_path = user.avatar_path.clone();
    let mut cover_path = user.cover_path.clone();
    let mut changed_label = Vec::new();

    if let Some(file) = form.avatar_file
        && file.size() > 0
    {
        if file.size() > 2 * 1024 * 1024 {
            invalid!(avatar_file => "Ukuran foto profil maksimal 2 MB.");
        }
        let bytes = file.bytes().await?;
        let Some(ext) = detect_safe_image_ext(&bytes) else {
            invalid!(avatar_file => "Format foto profil tidak valid. Gunakan JPG, PNG, atau WebP.");
        };
        let filename = format!("avatar_{}.{ext}", random_hex());
        let dir = PathBuf::from("public").join("uploads").join("profiles");
        tokio::fs::create_dir_all(&dir).await?;
        tokio::fs::write(dir.join(&filename), &bytes).await?;
        avatar_path = Some(format!("/uploads/profiles/{filename}"));
        changed_label.push("foto profil");
    }

    if let Some(file) = form.cover_file
        && file.size() > 0
    {
        if file.size() > 4 * 1024 * 1024 {
            invalid!(cover_file => "Ukuran foto sampul maksimal 4 MB.");
        }
        let bytes = file.bytes().await?;
        let Some(ext) = detect_safe_image_ext(&bytes) else {
            invalid!(cover_file => "Format foto sampul tidak valid. Gunakan JPG, PNG, atau WebP.");
        };
        let filename = format!("cover_{}.{ext}", random_hex());
        let dir = PathBuf::from("public").join("uploads").join("profiles");
        tokio::fs::create_dir_all(&dir).await?;
        tokio::fs::write(dir.join(&filename), &bytes).await?;
        cover_path = Some(format!("/uploads/profiles/{filename}"));
        changed_label.push("foto sampul");
    }

    if changed_label.is_empty() {
        return Ok(redirect!(show_profile));
    }

    let uid = user.id;
    let uname = user.name.clone();
    update!(user {
        avatar_path,
        cover_path,
        updated_by: Some(uid),
    })
    .await?;

    let ip = Some(request.ip().to_string());
    let ua = request.header("user-agent").map(|s| s.chars().take(500).collect());
    let what = changed_label.join(" & ");
    ActivityLog::record(
        "account.media_updated",
        format!("Pengguna \"{uname}\" memperbarui {what}."),
        Some(uid),
        ip,
        ua,
        None,
    )
    .await;

    Ok(redirect!(show_profile).with("status", format!("Berhasil memperbarui {what}.")))
}

pub async fn show_settings(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    Ok(inertia::render(
        "Admin/Account/Settings",
        props! {
            account => user,
        },
    ))
}

pub async fn update_password(
    auth: Auth<User>,
    Authenticated(mut user): Authenticated<User>,
    req: ValidRequest<UpdatePasswordInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();

    if form.new_password != form.new_password_confirmation {
        invalid!(new_password_confirmation => "Konfirmasi kata sandi baru tidak cocok.");
    }

    let valid = auth.validate(&user.email, &form.current_password).await?;
    if valid.is_none() {
        invalid!(current_password => "Kata sandi saat ini tidak sesuai.");
    }

    let uid = user.id;
    let uname = user.name.clone();
    update!(user {
        password: form.new_password.as_str(),
        updated_by: Some(uid),
    })
    .await?;

    let ip = Some(request.ip().to_string());
    let ua = request.header("user-agent").map(|s| s.chars().take(500).collect());
    ActivityLog::record(
        "account.password_changed",
        format!("Pengguna \"{uname}\" mengganti kata sandi akun."),
        Some(uid),
        ip,
        ua,
        Some(json!({ "self_service": true })),
    )
    .await;

    Ok(redirect!(show_settings).with("status", "Kata sandi akun berhasil diperbarui."))
}

fn non_empty(s: &str) -> Option<String> {
    let t = s.trim();
    if t.is_empty() { None } else { Some(t.to_owned()) }
}

fn random_hex() -> String {
    let mut rng = rand::rng();
    let bytes: [u8; 10] = rng.random();
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn detect_safe_image_ext(bytes: &[u8]) -> Option<&'static str> {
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
