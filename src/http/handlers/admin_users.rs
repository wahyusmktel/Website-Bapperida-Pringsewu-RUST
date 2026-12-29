use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use serde_json::json;

use crate::models::{ActivityLog, User};

#[laravel::input]
#[validate(authenticated)]
pub struct CreateUserInput {
    #[validate(required, min_length(3), max_length(150))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(200))]
    pub email: String,
    #[validate(required, min_length(8), max_length(100))]
    pub password: String,
    #[validate(required, min_length(3), max_length(40))]
    pub role: String,
    #[serde(default)]
    pub district_name: Option<String>,
    #[serde(default)]
    pub village_name: Option<String>,
    #[serde(default)]
    pub is_active: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateUserInput {
    #[validate(required, min_length(3), max_length(150))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(200))]
    pub email: String,
    #[serde(default)]
    pub password: Option<String>,
    #[validate(required, min_length(3), max_length(40))]
    pub role: String,
    #[serde(default)]
    pub district_name: Option<String>,
    #[serde(default)]
    pub village_name: Option<String>,
    #[serde(default)]
    pub is_active: bool,
}

pub async fn seed_demo_musrenbang_accounts_if_missing() -> laravel::Result<()> {
    let has_kec = User::query()
        .filter(User::email.eq("kec.gadingrejo@pringsewukab.go.id") & User::deleted_at.is_null())
        .first()
        .await?
        .is_some();

    if !has_kec {
        let _ = create!(User {
            name: "Admin Kecamatan Gadingrejo",
            email: "kec.gadingrejo@pringsewukab.go.id",
            email_verified_at: Some(laravel::now()),
            password: "PasswordKecamatan2026!",
            role: "admin_kecamatan",
            district_name: Some("Gadingrejo".to_owned()),
            village_name: None,
            is_active: true,
        })
        .await;
    }

    let has_pekon = User::query()
        .filter(User::email.eq("pekon.wonodadi@pringsewukab.go.id") & User::deleted_at.is_null())
        .first()
        .await?
        .is_some();

    if !has_pekon {
        let _ = create!(User {
            name: "Operator Pekon Wonodadi",
            email: "pekon.wonodadi@pringsewukab.go.id",
            email_verified_at: Some(laravel::now()),
            password: "PasswordPekon2026!",
            role: "admin_pekon",
            district_name: Some("Gadingrejo".to_owned()),
            village_name: Some("Wonodadi".to_owned()),
            is_active: true,
        })
        .await;
    }

    Ok(())
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    if user.role != "super_admin" {
        laravel::abort!(403);
    }

    seed_demo_musrenbang_accounts_if_missing().await?;

    let users = User::query()
        .filter(User::deleted_at.is_null())
        .order_by(User::role.asc())
        .order_by(User::name.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "Admin/Users/Index",
        props! {
            users,
        },
    ))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    req: ValidRequest<CreateUserInput>,
) -> laravel::Result<Redirect> {
    if actor.role != "super_admin" {
        laravel::abort!(403);
    }

    let (form, request) = req.into_parts();
    let existing = User::query()
        .filter(User::email.eq(&form.email) & User::deleted_at.is_null())
        .first()
        .await?;
    if existing.is_some() {
        invalid!(email => "Alamat email tersebut sudah terdaftar pada akun lain.");
    }

    let role = normalize_role(&form.role);
    let name = sanitize(&form.name, 150);
    let district_name = if role == "super_admin" {
        None
    } else {
        clean_opt(form.district_name.as_deref(), 100)
    };
    let village_name = if role == "admin_pekon" {
        clean_opt(form.village_name.as_deref(), 120)
    } else {
        None
    };

    if role == "admin_kecamatan" && district_name.is_none() {
        invalid!(district_name => "Pilih Kecamatan untuk akun Admin Kecamatan.");
    }
    if role == "admin_pekon" && (district_name.is_none() || village_name.is_none()) {
        invalid!(village_name => "Pilih Kecamatan dan Pekon/Kelurahan untuk akun Admin Pekon.");
    }

    let created = create!(User {
        name: name.clone(),
        email: form.email.clone(),
        email_verified_at: Some(laravel::now()),
        password: form.password.as_str(),
        role: role.to_owned(),
        district_name,
        village_name,
        is_active: form.is_active,
        created_by: Some(actor.id),
        updated_by: Some(actor.id),
    })
    .await?;

    record_log(
        &request,
        &actor,
        "user.created",
        format!("Menambahkan akun baru \"{name}\" ({}) dengan role {role}.", form.email),
        Some(json!({ "id": created.id, "role": role })),
    )
    .await;

    Ok(redirect!(index).with("status", "Akun pengguna baru berhasil dibuat."))
}

pub async fn update_item(
    Authenticated(actor): Authenticated<User>,
    mut target_user: User,
    req: ValidRequest<UpdateUserInput>,
) -> laravel::Result<Redirect> {
    if actor.role != "super_admin" {
        laravel::abort!(403);
    }
    if target_user.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let (form, request) = req.into_parts();
    let tid = target_user.id;
    let role = normalize_role(&form.role);
    let name = sanitize(&form.name, 150);
    let district_name = if role == "super_admin" {
        None
    } else {
        clean_opt(form.district_name.as_deref(), 100)
    };
    let village_name = if role == "admin_pekon" {
        clean_opt(form.village_name.as_deref(), 120)
    } else {
        None
    };

    if role == "admin_kecamatan" && district_name.is_none() {
        invalid!(district_name => "Pilih Kecamatan untuk akun Admin Kecamatan.");
    }
    if role == "admin_pekon" && (district_name.is_none() || village_name.is_none()) {
        invalid!(village_name => "Pilih Kecamatan dan Pekon/Kelurahan untuk akun Admin Pekon.");
    }

    let new_pw = form
        .password
        .as_deref()
        .map(str::trim)
        .filter(|p| !p.is_empty());

    if let Some(pw) = new_pw {
        if pw.len() < 8 {
            invalid!(password => "Kata sandi baru minimal 8 karakter.");
        }
        update!(target_user {
            name: name.clone(),
            email: form.email.clone(),
            password: pw,
            role: role.to_owned(),
            district_name,
            village_name,
            is_active: form.is_active,
            updated_by: Some(actor.id),
        })
        .await?;
    } else {
        update!(target_user {
            name: name.clone(),
            email: form.email.clone(),
            role: role.to_owned(),
            district_name,
            village_name,
            is_active: form.is_active,
            updated_by: Some(actor.id),
        })
        .await?;
    }

    record_log(
        &request,
        &actor,
        "user.updated",
        format!("Memperbarui akun \"{name}\" (role: {role})."),
        Some(json!({ "id": tid, "role": role })),
    )
    .await;

    Ok(redirect!(index).with("status", "Data akun pengguna berhasil diperbarui."))
}

pub async fn toggle(
    Authenticated(actor): Authenticated<User>,
    mut target_user: User,
    request: Request,
) -> laravel::Result<Redirect> {
    if actor.role != "super_admin" {
        laravel::abort!(403);
    }
    if target_user.deleted_at.is_some() {
        laravel::abort!(404);
    }
    if target_user.id == actor.id {
        return Ok(redirect!(index).with("status", "Tidak dapat menonaktifkan akun Anda sendiri."));
    }

    let next_val = !target_user.is_active;
    let tid = target_user.id;
    let name = target_user.name.clone();

    update!(target_user {
        is_active: next_val,
        updated_by: Some(actor.id),
    })
    .await?;

    record_log(
        &request,
        &actor,
        "user.toggled",
        format!(
            "{} akun \"{name}\".",
            if next_val { "Mengaktifkan" } else { "Menonaktifkan" }
        ),
        Some(json!({ "id": tid, "is_active": next_val })),
    )
    .await;

    Ok(redirect!(index).with("status", "Status aktif akun pengguna diperbarui."))
}

pub async fn destroy(
    Authenticated(actor): Authenticated<User>,
    mut target_user: User,
    request: Request,
) -> laravel::Result<Redirect> {
    if actor.role != "super_admin" {
        laravel::abort!(403);
    }
    if target_user.deleted_at.is_some() {
        laravel::abort!(404);
    }
    if target_user.id == actor.id {
        return Ok(redirect!(index).with("status", "Tidak dapat menghapus akun yang sedang aktif digunakan."));
    }

    let tid = target_user.id;
    let name = target_user.name.clone();

    update!(target_user {
        is_active: false,
        deleted_at: Some(laravel::now()),
        updated_by: Some(actor.id),
    })
    .await?;

    record_log(
        &request,
        &actor,
        "user.deleted",
        format!("Menghapus (soft-delete) akun \"{name}\"."),
        Some(json!({ "id": tid })),
    )
    .await;

    Ok(redirect!(index).with("status", "Akun pengguna berhasil dihapus."))
}

fn normalize_role(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "super_admin" => "super_admin",
        "admin_kecamatan" => "admin_kecamatan",
        "admin_pekon" => "admin_pekon",
        _ => "admin_pekon",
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

fn clean_opt(raw: Option<&str>, max_len: usize) -> Option<String> {
    raw.map(|s| sanitize(s, max_len)).filter(|s| !s.is_empty())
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
