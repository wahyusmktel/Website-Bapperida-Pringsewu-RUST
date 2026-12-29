use std::path::PathBuf;

use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use rand::Rng;
use serde_json::json;

use crate::models::{ActivityLog, Podcast, User};

const MAX_IMAGE_BYTES: u64 = 4 * 1024 * 1024;
const MAX_AUDIO_BYTES: u64 = 50 * 1024 * 1024;

#[laravel::input]
#[validate(authenticated)]
pub struct PodcastInput {
    #[validate(required, min_length(4), max_length(20))]
    pub media_type: String,
    pub episode_number: i32,
    #[validate(required, min_length(3), max_length(220))]
    pub title: String,
    #[serde(default)]
    pub host_or_guest: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub duration_label: String,
    #[validate(required, min_length(10), max_length(2000))]
    pub description: String,
    #[serde(default)]
    pub youtube_url: Option<String>,
    #[serde(default)]
    pub published_date: String,
    #[serde(default)]
    pub is_featured: bool,
    #[serde(default)]
    pub is_active: bool,
    #[validate(image, max_kilobytes(4096))]
    pub cover_file: Option<UploadedFile>,
    #[validate(max_kilobytes(51200))]
    pub audio_file: Option<UploadedFile>,
}

pub async fn index(_user: Authenticated<User>) -> laravel::Result<Page> {
    Podcast::seed_defaults_if_empty().await?;

    let episodes = Podcast::query()
        .filter(Podcast::deleted_at.is_null())
        .order_by(Podcast::episode_number.desc())
        .order_by(Podcast::created_at.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "Admin/Podcasts/Index",
        props! {
            episodes,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    req: ValidRequest<PodcastInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();
    let media_type = if form.media_type.trim().eq_ignore_ascii_case("video") {
        "video"
    } else {
        "audio"
    };
    let title = sanitize(&form.title, 220);
    let host_or_guest = sanitize(&form.host_or_guest, 200);
    let category = sanitize(&form.category, 60);
    let duration_label = sanitize(&form.duration_label, 20);
    let description = sanitize_body(&form.description);
    let published_date = sanitize(&form.published_date, 20);

    let cover_image = match form.cover_file {
        Some(file) => Some(save_verified_image(file).await?),
        None => None,
    };

    let audio_path = if media_type == "audio" {
        match form.audio_file {
            Some(file) => Some(save_verified_audio(file).await?),
            None => invalid!(audio_file => "Unggah file audio podcast (MP3, WAV, OGG, atau M4A)."),
        }
    } else {
        None
    };

    let youtube_url = if media_type == "video" {
        let raw = form.youtube_url.as_deref().unwrap_or("").trim();
        if !raw.contains("youtube.com") && !raw.contains("youtu.be") {
            invalid!(youtube_url => "Masukkan tautan video YouTube yang valid (youtube.com atau youtu.be).");
        }
        Some(raw.chars().take(300).collect::<String>())
    } else {
        None
    };

    let created = create!(Podcast {
        media_type: media_type.to_owned(),
        episode_number: form.episode_number.max(1),
        title: title.clone(),
        host_or_guest,
        category: if category.is_empty() {
            "Perencanaan".to_owned()
        } else {
            category
        },
        duration_label: if duration_label.is_empty() {
            "15:00".to_owned()
        } else {
            duration_label
        },
        description,
        cover_image,
        audio_path,
        youtube_url,
        published_date: if published_date.is_empty() {
            "2026-03-01".to_owned()
        } else {
            published_date
        },
        play_count: 0,
        is_featured: form.is_featured,
        is_active: form.is_active,
        created_by: Some(user.id),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "podcast.created",
        format!("Menambahkan episode SWARA BAPPERIDA ({media_type}): \"{title}\"."),
        Some(json!({ "id": created.id, "media_type": media_type })),
    )
    .await;

    Ok(redirect!(index).with("status", "Episode SWARA BAPPERIDA berhasil ditambahkan."))
}

pub async fn update_item(
    Authenticated(user): Authenticated<User>,
    mut podcast: Podcast,
    req: ValidRequest<PodcastInput>,
) -> laravel::Result<Redirect> {
    if podcast.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let (form, request) = req.into_parts();
    let pid = podcast.id;
    let media_type = if form.media_type.trim().eq_ignore_ascii_case("video") {
        "video"
    } else {
        "audio"
    };
    let title = sanitize(&form.title, 220);
    let host_or_guest = sanitize(&form.host_or_guest, 200);
    let category = sanitize(&form.category, 60);
    let duration_label = sanitize(&form.duration_label, 20);
    let description = sanitize_body(&form.description);
    let published_date = sanitize(&form.published_date, 20);

    let cover_image = match form.cover_file {
        Some(file) => Some(save_verified_image(file).await?),
        None => podcast.cover_image.clone(),
    };

    let audio_path = if media_type == "audio" {
        match form.audio_file {
            Some(file) => Some(save_verified_audio(file).await?),
            None => podcast.audio_path.clone(),
        }
    } else {
        None
    };

    let youtube_url = if media_type == "video" {
        let raw = form.youtube_url.as_deref().unwrap_or("").trim();
        if !raw.contains("youtube.com") && !raw.contains("youtu.be") {
            invalid!(youtube_url => "Masukkan tautan video YouTube yang valid.");
        }
        Some(raw.chars().take(300).collect::<String>())
    } else {
        None
    };

    update!(podcast {
        media_type: media_type.to_owned(),
        episode_number: form.episode_number.max(1),
        title: title.clone(),
        host_or_guest,
        category: if category.is_empty() {
            "Perencanaan".to_owned()
        } else {
            category
        },
        duration_label: if duration_label.is_empty() {
            "15:00".to_owned()
        } else {
            duration_label
        },
        description,
        cover_image,
        audio_path,
        youtube_url,
        published_date: if published_date.is_empty() {
            podcast.published_date.clone()
        } else {
            published_date
        },
        is_featured: form.is_featured,
        is_active: form.is_active,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "podcast.updated",
        format!("Memperbarui episode SWARA BAPPERIDA: \"{title}\"."),
        Some(json!({ "id": pid })),
    )
    .await;

    Ok(redirect!(index).with("status", "Episode SWARA BAPPERIDA berhasil diperbarui."))
}

pub async fn toggle(
    Authenticated(user): Authenticated<User>,
    mut podcast: Podcast,
    request: Request,
) -> laravel::Result<Redirect> {
    if podcast.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let next_active = !podcast.is_active;
    let pid = podcast.id;
    let title = podcast.title.clone();

    update!(podcast {
        is_active: next_active,
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "podcast.toggled",
        format!(
            "{} episode SWARA BAPPERIDA: \"{title}\".",
            if next_active { "Menampilkan" } else { "Menyembunyikan" }
        ),
        Some(json!({ "id": pid, "is_active": next_active })),
    )
    .await;

    Ok(redirect!(index).with("status", "Status tampilan episode diperbarui."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut podcast: Podcast,
    request: Request,
) -> laravel::Result<Redirect> {
    if podcast.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let pid = podcast.id;
    let title = podcast.title.clone();

    update!(podcast {
        is_active: false,
        deleted_at: Some(laravel::now()),
        updated_by: Some(user.id),
    })
    .await?;

    record_log(
        &request,
        &user,
        "podcast.deleted",
        format!("Menghapus (soft-delete) episode SWARA BAPPERIDA: \"{title}\"."),
        Some(json!({ "id": pid })),
    )
    .await;

    Ok(redirect!(index).with("status", "Episode SWARA BAPPERIDA berhasil dihapus."))
}

async fn save_verified_image(file: UploadedFile) -> laravel::Result<String> {
    if file.size() > MAX_IMAGE_BYTES {
        invalid!(cover_file => "Ukuran cover album maksimal 4 MB.");
    }
    let bytes = file.bytes().await?;
    let Some(ext) = detect_safe_image_extension(&bytes) else {
        invalid!(cover_file => "Format gambar tidak valid. Gunakan JPG, PNG, atau WebP asli.");
    };
    let filename = format!("{}.{ext}", generate_random_hex());
    let dir = PathBuf::from("public").join("uploads").join("podcasts").join("covers");
    tokio::fs::create_dir_all(&dir).await?;
    tokio::fs::write(dir.join(&filename), &bytes).await?;
    Ok(format!("/uploads/podcasts/covers/{filename}"))
}

async fn save_verified_audio(file: UploadedFile) -> laravel::Result<String> {
    if file.size() > MAX_AUDIO_BYTES {
        invalid!(audio_file => "Ukuran file audio maksimal 50 MB.");
    }
    let bytes = file.bytes().await?;
    let Some(ext) = detect_safe_audio_extension(&bytes) else {
        invalid!(audio_file => "Format audio tidak valid. Gunakan file MP3, WAV, OGG, atau M4A asli.");
    };
    let filename = format!("{}.{ext}", generate_random_hex());
    let dir = PathBuf::from("public").join("uploads").join("podcasts").join("audio");
    tokio::fs::create_dir_all(&dir).await?;
    tokio::fs::write(dir.join(&filename), &bytes).await?;
    Ok(format!("/uploads/podcasts/audio/{filename}"))
}

fn generate_random_hex() -> String {
    let mut rng = rand::rng();
    let bytes: [u8; 16] = rng.random();
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn detect_safe_image_extension(bytes: &[u8]) -> Option<&'static str> {
    if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
        return Some("jpg");
    }
    if bytes.len() >= 8 && bytes[..8] == [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A] {
        return Some("png");
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some("webp");
    }
    None
}

fn detect_safe_audio_extension(bytes: &[u8]) -> Option<&'static str> {
    // MP3: ID3 tag or MPEG sync frame (0xFF 0xFB / 0xF3 / 0xF2 / 0xE0+)
    if bytes.len() >= 3 && &bytes[0..3] == b"ID3" {
        return Some("mp3");
    }
    if bytes.len() >= 2 && bytes[0] == 0xFF && (bytes[1] & 0xE0) == 0xE0 {
        return Some("mp3");
    }
    // WAV: RIFF....WAVE
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WAVE" {
        return Some("wav");
    }
    // OGG: OggS
    if bytes.len() >= 4 && &bytes[0..4] == b"OggS" {
        return Some("ogg");
    }
    // M4A / MP4 audio: ....ftyp
    if bytes.len() >= 12 && &bytes[4..8] == b"ftyp" {
        return Some("m4a");
    }
    None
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

fn sanitize_body(raw: &str) -> String {
    raw.replace('\0', "")
        .replace('<', "")
        .replace('>', "")
        .trim()
        .to_owned()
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
