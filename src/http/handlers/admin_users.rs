use laravel::auth::Authenticated;
use laravel::http::{Response, header};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use serde_json::json;

use crate::models::{ActivityLog, User};

#[laravel::input]
#[validate(authenticated)]
pub struct BulkGenerateUsersInput {
    /// "admin_kecamatan" | "admin_pekon"
    #[validate(required, min_length(4), max_length(40))]
    pub target_role: String,
    #[serde(default)]
    pub district_filter: String,
    #[validate(required, min_length(8), max_length(100))]
    pub default_password: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ResetPasswordInput {
    #[validate(required, min_length(8), max_length(100))]
    pub new_password: String,
}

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

    let has_sppg = User::query()
        .filter(User::email.eq("sppg.gadingrejo@pringsewukab.go.id") & User::deleted_at.is_null())
        .first()
        .await?
        .is_some();

    if !has_sppg {
        let _ = create!(User {
            name: "Pengelola SPPG Gadingrejo Timur",
            email: "sppg.gadingrejo@pringsewukab.go.id",
            email_verified_at: Some(laravel::now()),
            password: "PasswordSppg2026!",
            role: "pengelola_sppg",
            district_name: Some("Gadingrejo".to_owned()),
            village_name: Some("Gadingrejo Timur".to_owned()),
            is_active: true,
        })
        .await;
    }

    Ok(())
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    if !matches!(user.role.as_str(), "super_admin" | "admin_kecamatan") {
        laravel::abort!(403);
    }

    seed_demo_musrenbang_accounts_if_missing().await?;

    let all_users = User::query()
        .filter(User::deleted_at.is_null())
        .order_by(User::role.asc())
        .order_by(User::district_name.asc())
        .order_by(User::name.asc())
        .get()
        .await?;

    let scoped_users: Vec<User> = if user.role == "super_admin" {
        all_users
    } else {
        let my_dist = user
            .district_name
            .as_deref()
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        all_users
            .into_iter()
            .filter(|u| {
                matches!(u.role.as_str(), "admin_pekon" | "pengelola_sppg")
                    && u.district_name
                        .as_deref()
                        .unwrap_or("")
                        .trim()
                        .to_ascii_lowercase()
                        == my_dist
            })
            .collect()
    };

    Ok(inertia::render(
        "Admin/Users/Index",
        props! {
            users => scoped_users,
            actorRole => user.role,
            actorDistrict => user.district_name,
        },
    ))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    req: ValidRequest<CreateUserInput>,
) -> laravel::Result<Redirect> {
    if !matches!(actor.role.as_str(), "super_admin" | "admin_kecamatan") {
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
    if actor.role == "admin_kecamatan" && !matches!(role, "admin_pekon" | "pengelola_sppg") {
        laravel::abort!(403);
    }

    let name = sanitize(&form.name, 150);
    let district_name = if role == "super_admin" {
        None
    } else if actor.role == "admin_kecamatan" {
        actor.district_name.clone()
    } else {
        clean_opt(form.district_name.as_deref(), 100)
    };
    let village_name = if role == "admin_pekon" || role == "pengelola_sppg" {
        clean_opt(form.village_name.as_deref(), 120)
    } else {
        None
    };

    if (role == "admin_kecamatan" || role == "pengelola_sppg") && district_name.is_none() {
        invalid!(district_name => "Pilih Kecamatan untuk akun ini.");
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
    if !can_manage_target(&actor, &target_user) {
        laravel::abort!(403);
    }
    if target_user.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let (form, request) = req.into_parts();
    let tid = target_user.id;
    let role = normalize_role(&form.role);
    if actor.role == "admin_kecamatan" && !matches!(role, "admin_pekon" | "pengelola_sppg") {
        laravel::abort!(403);
    }

    let name = sanitize(&form.name, 150);
    let district_name = if role == "super_admin" {
        None
    } else if actor.role == "admin_kecamatan" {
        actor.district_name.clone()
    } else {
        clean_opt(form.district_name.as_deref(), 100)
    };
    let village_name = if role == "admin_pekon" || role == "pengelola_sppg" {
        clean_opt(form.village_name.as_deref(), 120)
    } else {
        None
    };

    if (role == "admin_kecamatan" || role == "pengelola_sppg") && district_name.is_none() {
        invalid!(district_name => "Pilih Kecamatan untuk akun ini.");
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
    if !can_manage_target(&actor, &target_user) {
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

/// Reset kata sandi akun oleh Super Admin (semua role) atau Admin Kecamatan (admin_pekon & pengelola_sppg di wilayahnya)
pub async fn reset_password(
    Authenticated(actor): Authenticated<User>,
    mut target_user: User,
    req: ValidRequest<ResetPasswordInput>,
) -> laravel::Result<Redirect> {
    if !can_manage_target(&actor, &target_user) {
        laravel::abort!(403);
    }
    if target_user.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let (form, request) = req.into_parts();
    let tid = target_user.id;
    let name = target_user.name.clone();
    let email = target_user.email.clone();

    update!(target_user {
        password: form.new_password.as_str(),
        failed_login_attempts: 0,
        locked_until: None::<laravel::time::Timestamp>,
        updated_by: Some(actor.id),
    })
    .await?;

    record_log(
        &request,
        &actor,
        "user.password_reset",
        format!("Mereset kata sandi akun \"{name}\" ({email})."),
        Some(json!({ "id": tid })),
    )
    .await;

    Ok(redirect!(index).with(
        "status",
        format!("Kata sandi akun {name} ({email}) berhasil direset."),
    ))
}

/// Generate massal akun Admin Kecamatan (9 Kec.) & Admin Pekon (131 Pekon Kemendagri)
/// Super Admin dapat generate semua; Admin Kecamatan dapat generate seluruh Pekon di kecamatannya sendiri.
pub async fn bulk_generate(
    Authenticated(actor): Authenticated<User>,
    req: ValidRequest<BulkGenerateUsersInput>,
) -> laravel::Result<Redirect> {
    if !matches!(actor.role.as_str(), "super_admin" | "admin_kecamatan") {
        laravel::abort!(403);
    }

    let (form, request) = req.into_parts();
    let target_role = match form.target_role.trim() {
        "admin_kecamatan" => "admin_kecamatan",
        _ => "admin_pekon",
    };

    if actor.role == "admin_kecamatan" && target_role != "admin_kecamatan" && target_role != "admin_pekon" {
        laravel::abort!(403);
    }
    if actor.role == "admin_kecamatan" && target_role == "admin_kecamatan" {
        laravel::abort!(403);
    }

    let raw = tokio::fs::read_to_string("public/data/pringsewu_villages.json")
        .await
        .unwrap_or_else(|_| "[]".to_owned());
    let parsed: serde_json::Value = serde_json::from_str(&raw).unwrap_or_else(|_| json!([]));
    let Some(districts_arr) = parsed.as_array() else {
        return Ok(redirect!(index).with("status", "Data wilayah resmi tidak ditemukan."));
    };

    let scope_district = if actor.role == "admin_kecamatan" {
        actor.district_name.clone().unwrap_or_default()
    } else {
        form.district_filter.trim().to_owned()
    };

    let mut created_count = 0usize;
    let mut skipped_count = 0usize;

    for d_item in districts_arr {
        let d_name = d_item.get("name").and_then(|v| v.as_str()).unwrap_or("").trim();
        if d_name.is_empty() {
            continue;
        }
        if !scope_district.is_empty()
            && !scope_district.eq_ignore_ascii_case("all")
            && !d_name.eq_ignore_ascii_case(&scope_district)
        {
            continue;
        }

        let d_slug = slugify_id(d_name);

        if target_role == "admin_kecamatan" {
            let email = format!("kec.{d_slug}@pringsewukab.go.id");
            let exists = User::query()
                .filter(User::email.eq(&email) & User::deleted_at.is_null())
                .first()
                .await?
                .is_some();
            if exists {
                skipped_count += 1;
                continue;
            }
            let _ = create!(User {
                name: format!("Admin Kecamatan {d_name}"),
                email,
                email_verified_at: Some(laravel::now()),
                password: form.default_password.as_str(),
                role: "admin_kecamatan".to_owned(),
                district_name: Some(d_name.to_owned()),
                village_name: None,
                is_active: true,
                created_by: Some(actor.id),
                updated_by: Some(actor.id),
            })
            .await;
            created_count += 1;
        } else if let Some(villages) = d_item.get("villages").and_then(|v| v.as_array()) {
            for v_item in villages {
                let v_name = v_item.get("name").and_then(|v| v.as_str()).unwrap_or("").trim();
                if v_name.is_empty() {
                    continue;
                }
                let v_slug = slugify_id(v_name);
                let email = format!("pekon.{v_slug}.{d_slug}@pringsewukab.go.id");
                let exists = User::query()
                    .filter(User::email.eq(&email) & User::deleted_at.is_null())
                    .first()
                    .await?
                    .is_some();
                if exists {
                    skipped_count += 1;
                    continue;
                }
                let _ = create!(User {
                    name: format!("Operator Pekon {v_name}"),
                    email,
                    email_verified_at: Some(laravel::now()),
                    password: form.default_password.as_str(),
                    role: "admin_pekon".to_owned(),
                    district_name: Some(d_name.to_owned()),
                    village_name: Some(v_name.to_owned()),
                    is_active: true,
                    created_by: Some(actor.id),
                    updated_by: Some(actor.id),
                })
                .await;
                created_count += 1;
            }
        }
    }

    record_log(
        &request,
        &actor,
        "user.bulk_generated",
        format!(
            "Generate massal akun {target_role}: {created_count} akun baru dibuat, {skipped_count} sudah ada."
        ),
        Some(json!({ "target_role": target_role, "created": created_count, "skipped": skipped_count })),
    )
    .await;

    Ok(redirect!(index).with(
        "status",
        format!(
            "Generate massal selesai: {created_count} akun baru berhasil dibuat ({skipped_count} akun sudah terdaftar)."
        ),
    ))
}

/// Export Excel (.xls SpreadsheetML terdesain rapi) untuk distribusi akun resmi
pub async fn export_excel(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    if !matches!(user.role.as_str(), "super_admin" | "admin_kecamatan") {
        laravel::abort!(403);
    }

    let all_users = User::query()
        .filter(User::deleted_at.is_null())
        .order_by(User::role.asc())
        .order_by(User::district_name.asc())
        .order_by(User::village_name.asc())
        .order_by(User::name.asc())
        .get()
        .await?;

    let scoped: Vec<User> = if user.role == "super_admin" {
        all_users
    } else {
        let my_dist = user
            .district_name
            .as_deref()
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        all_users
            .into_iter()
            .filter(|u| {
                matches!(u.role.as_str(), "admin_pekon" | "pengelola_sppg")
                    && u.district_name
                        .as_deref()
                        .unwrap_or("")
                        .trim()
                        .to_ascii_lowercase()
                        == my_dist
            })
            .collect()
    };

    let today: String = laravel::now().to_string().chars().take(10).collect();
    let scope_label = if user.role == "super_admin" {
        "Seluruh Kabupaten Pringsewu (9 Kecamatan &amp; 131 Pekon)".to_owned()
    } else {
        format!(
            "Wilayah Kecamatan {}",
            xml_esc(user.district_name.as_deref().unwrap_or("-"))
        )
    };

    let kec_users: Vec<&User> = scoped
        .iter()
        .filter(|u| u.role == "admin_kecamatan")
        .collect();
    let pekon_users: Vec<&User> = scoped
        .iter()
        .filter(|u| u.role == "admin_pekon")
        .collect();

    let build_rows = |list: &[&User]| -> String {
        let mut out = String::new();
        for (idx, u) in list.iter().enumerate() {
            let role_lbl = match u.role.as_str() {
                "admin_kecamatan" => "Admin Kecamatan",
                "admin_pekon" => "Admin Pekon / Kelurahan",
                other => other,
            };
            let style = if idx % 2 == 1 { "RowAlt" } else { "RowStd" };
            let status_lbl = if u.is_active { "AKTIF" } else { "NONAKTIF" };
            let default_hint = "Sesuai Password Default Generate / Reset";
            let last_login = u
                .last_login_at
                .map(format_timestamp_id_wib)
                .unwrap_or_else(|| "Belum Pernah Login".to_owned());

            out.push_str(&format!(
                r##"<Row ss:Height="22">
  <Cell ss:StyleID="{style}Center"><Data ss:Type="Number">{no}</Data></Cell>
  <Cell ss:StyleID="{style}"><Data ss:Type="String">{name}</Data></Cell>
  <Cell ss:StyleID="{style}Mono"><Data ss:Type="String">{email}</Data></Cell>
  <Cell ss:StyleID="{style}Center"><Data ss:Type="String">{role}</Data></Cell>
  <Cell ss:StyleID="{style}"><Data ss:Type="String">{dist}</Data></Cell>
  <Cell ss:StyleID="{style}"><Data ss:Type="String">{vil}</Data></Cell>
  <Cell ss:StyleID="{style}Center"><Data ss:Type="String">{status}</Data></Cell>
  <Cell ss:StyleID="{style}"><Data ss:Type="String">{hint}</Data></Cell>
  <Cell ss:StyleID="{style}Center"><Data ss:Type="String">{last}</Data></Cell>
</Row>
"##,
                no = idx + 1,
                name = xml_esc(&u.name),
                email = xml_esc(&u.email),
                role = xml_esc(role_lbl),
                dist = xml_esc(u.district_name.as_deref().unwrap_or("-")),
                vil = xml_esc(u.village_name.as_deref().unwrap_or("-")),
                status = status_lbl,
                hint = default_hint,
                last = xml_esc(&last_login),
            ));
        }
        out
    };

    let kec_rows_xml = build_rows(&kec_users);
    let pekon_rows_xml = build_rows(&pekon_users);

    let kec_sheet_xml = if user.role == "super_admin" {
        format!(
            r##" <Worksheet ss:Name="Admin Kecamatan">
  <Table>
   <Column ss:Width="36"/>
   <Column ss:Width="195"/>
   <Column ss:Width="235"/>
   <Column ss:Width="145"/>
   <Column ss:Width="115"/>
   <Column ss:Width="120"/>
   <Column ss:Width="75"/>
   <Column ss:Width="210"/>
   <Column ss:Width="135"/>
   <Row ss:Height="26">
    <Cell ss:MergeAcross="8" ss:StyleID="Title"><Data ss:Type="String">DISTRIBUSI AKUN ADMIN KECAMATAN — PORTAL BAPPERIDA KABUPATEN PRINGSEWU</Data></Cell>
   </Row>
   <Row ss:Height="20">
    <Cell ss:MergeAcross="8" ss:StyleID="Subtitle"><Data ss:Type="String">Cakupan: {scope_label} | Tanggal Unduh: {today} | Portal Login: /auth/signin | Total Akun Kecamatan: {kec_total}</Data></Cell>
   </Row>
   <Row ss:Height="10"/>
   <Row ss:Height="26">
    <Cell ss:StyleID="Header"><Data ss:Type="String">No</Data></Cell>
    <Cell ss:StyleID="Header"><Data ss:Type="String">Nama Lengkap / Instansi</Data></Cell>
    <Cell ss:StyleID="Header"><Data ss:Type="String">Email Login</Data></Cell>
    <Cell ss:StyleID="Header"><Data ss:Type="String">Peran (Role)</Data></Cell>
    <Cell ss:StyleID="Header"><Data ss:Type="String">Kecamatan</Data></Cell>
    <Cell ss:StyleID="Header"><Data ss:Type="String">Pekon / Kelurahan</Data></Cell>
    <Cell ss:StyleID="Header"><Data ss:Type="String">Status</Data></Cell>
    <Cell ss:StyleID="Header"><Data ss:Type="String">Keterangan Password</Data></Cell>
    <Cell ss:StyleID="Header"><Data ss:Type="String">Login Terakhir</Data></Cell>
   </Row>
   {kec_rows_xml}
  </Table>
 </Worksheet>
"##,
            kec_total = kec_users.len(),
        )
    } else {
        String::new()
    };

    let xml = format!(
        r##"<?xml version="1.0" encoding="UTF-8"?>
<?mso-application progid="Excel.Sheet"?>
<Workbook xmlns="urn:schemas-microsoft-com:office:spreadsheet"
 xmlns:o="urn:schemas-microsoft-com:office:office"
 xmlns:x="urn:schemas-microsoft-com:office:excel"
 xmlns:ss="urn:schemas-microsoft-com:office:spreadsheet">
 <Styles>
  <Style ss:ID="Title">
   <Font ss:FontName="Calibri" ss:Size="14" ss:Bold="1" ss:Color="#024425"/>
   <Alignment ss:Horizontal="Left" ss:Vertical="Center"/>
  </Style>
  <Style ss:ID="Subtitle">
   <Font ss:FontName="Calibri" ss:Size="10" ss:Italic="1" ss:Color="#475569"/>
   <Alignment ss:Horizontal="Left" ss:Vertical="Center"/>
  </Style>
  <Style ss:ID="Header">
   <Font ss:FontName="Calibri" ss:Size="10" ss:Bold="1" ss:Color="#FFFFFF"/>
   <Interior ss:Color="#024425" ss:Pattern="Solid"/>
   <Alignment ss:Horizontal="Center" ss:Vertical="Center" ss:WrapText="1"/>
   <Borders>
    <Border ss:Position="Bottom" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#024425"/>
    <Border ss:Position="Top" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#024425"/>
    <Border ss:Position="Left" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#065F46"/>
    <Border ss:Position="Right" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#065F46"/>
   </Borders>
  </Style>
  <Style ss:ID="RowStd">
   <Font ss:FontName="Calibri" ss:Size="10" ss:Color="#0F172A"/>
   <Alignment ss:Vertical="Center" ss:WrapText="1"/>
   <Borders><Border ss:Position="Bottom" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#E2E8F0"/></Borders>
  </Style>
  <Style ss:ID="RowStdCenter">
   <Font ss:FontName="Calibri" ss:Size="10" ss:Color="#0F172A"/>
   <Alignment ss:Horizontal="Center" ss:Vertical="Center"/>
   <Borders><Border ss:Position="Bottom" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#E2E8F0"/></Borders>
  </Style>
  <Style ss:ID="RowStdMono">
   <Font ss:FontName="Consolas" ss:Size="9.5" ss:Color="#024425"/>
   <Alignment ss:Vertical="Center"/>
   <Borders><Border ss:Position="Bottom" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#E2E8F0"/></Borders>
  </Style>
  <Style ss:ID="RowAlt">
   <Font ss:FontName="Calibri" ss:Size="10" ss:Color="#0F172A"/>
   <Interior ss:Color="#F8FAFC" ss:Pattern="Solid"/>
   <Alignment ss:Vertical="Center" ss:WrapText="1"/>
   <Borders><Border ss:Position="Bottom" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#E2E8F0"/></Borders>
  </Style>
  <Style ss:ID="RowAltCenter">
   <Font ss:FontName="Calibri" ss:Size="10" ss:Color="#0F172A"/>
   <Interior ss:Color="#F8FAFC" ss:Pattern="Solid"/>
   <Alignment ss:Horizontal="Center" ss:Vertical="Center"/>
   <Borders><Border ss:Position="Bottom" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#E2E8F0"/></Borders>
  </Style>
  <Style ss:ID="RowAltMono">
   <Font ss:FontName="Consolas" ss:Size="9.5" ss:Color="#024425"/>
   <Interior ss:Color="#F8FAFC" ss:Pattern="Solid"/>
   <Alignment ss:Vertical="Center"/>
   <Borders><Border ss:Position="Bottom" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#E2E8F0"/></Borders>
  </Style>
 </Styles>
{kec_sheet_xml} <Worksheet ss:Name="Admin Pekon">
  <Table>
   <Column ss:Width="36"/>
   <Column ss:Width="195"/>
   <Column ss:Width="235"/>
   <Column ss:Width="145"/>
   <Column ss:Width="115"/>
   <Column ss:Width="135"/>
   <Column ss:Width="75"/>
   <Column ss:Width="210"/>
   <Column ss:Width="135"/>
   <Row ss:Height="26">
    <Cell ss:MergeAcross="8" ss:StyleID="Title"><Data ss:Type="String">DISTRIBUSI AKUN ADMIN PEKON / KELURAHAN — PORTAL BAPPERIDA KABUPATEN PRINGSEWU</Data></Cell>
   </Row>
   <Row ss:Height="20">
    <Cell ss:MergeAcross="8" ss:StyleID="Subtitle"><Data ss:Type="String">Cakupan: {scope_label} | Tanggal Unduh: {today} | Portal Login: /auth/signin | Total Akun Pekon: {pekon_total}</Data></Cell>
   </Row>
   <Row ss:Height="10"/>
   <Row ss:Height="26">
    <Cell ss:StyleID="Header"><Data ss:Type="String">No</Data></Cell>
    <Cell ss:StyleID="Header"><Data ss:Type="String">Nama Lengkap / Instansi</Data></Cell>
    <Cell ss:StyleID="Header"><Data ss:Type="String">Email Login</Data></Cell>
    <Cell ss:StyleID="Header"><Data ss:Type="String">Peran (Role)</Data></Cell>
    <Cell ss:StyleID="Header"><Data ss:Type="String">Kecamatan</Data></Cell>
    <Cell ss:StyleID="Header"><Data ss:Type="String">Pekon / Kelurahan</Data></Cell>
    <Cell ss:StyleID="Header"><Data ss:Type="String">Status</Data></Cell>
    <Cell ss:StyleID="Header"><Data ss:Type="String">Keterangan Password</Data></Cell>
    <Cell ss:StyleID="Header"><Data ss:Type="String">Login Terakhir</Data></Cell>
   </Row>
   {pekon_rows_xml}
  </Table>
 </Worksheet>
</Workbook>"##,
        pekon_total = pekon_users.len(),
    );

    let mut res = Response::new(xml);
    res.headers_mut().insert(
        header::CONTENT_TYPE,
        "application/vnd.ms-excel; charset=utf-8".parse().unwrap(),
    );
    res.headers_mut().insert(
        header::CONTENT_DISPOSITION,
        format!("attachment; filename=\"Distribusi_Akun_BAPPERIDA_Pringsewu_{today}.xls\"")
            .parse()
            .unwrap(),
    );
    Ok(res)
}

/// Direktori Identitas Operator & Kontak (Super Admin: 3 role; Admin Kecamatan: khusus Admin Pekon wilayahnya)
pub async fn operator_directory(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    if !matches!(user.role.as_str(), "super_admin" | "admin_kecamatan") {
        laravel::abort!(403);
    }

    seed_demo_musrenbang_accounts_if_missing().await?;

    let all_users = User::query()
        .filter(User::deleted_at.is_null())
        .order_by(User::role.asc())
        .order_by(User::district_name.asc())
        .order_by(User::village_name.asc())
        .order_by(User::name.asc())
        .get()
        .await?;

    let scoped: Vec<User> = if user.role == "super_admin" {
        all_users
            .into_iter()
            .filter(|u| matches!(u.role.as_str(), "admin_kecamatan" | "admin_pekon" | "pengelola_sppg"))
            .collect()
    } else {
        let my_dist = user
            .district_name
            .as_deref()
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        all_users
            .into_iter()
            .filter(|u| {
                matches!(u.role.as_str(), "admin_pekon" | "pengelola_sppg")
                    && u.district_name
                        .as_deref()
                        .unwrap_or("")
                        .trim()
                        .to_ascii_lowercase()
                        == my_dist
            })
            .collect()
    };

    let total = scoped.len();
    let phone_complete = scoped
        .iter()
        .filter(|u| u.phone.as_deref().is_some_and(|p| !p.trim().is_empty()))
        .count();

    let operators: Vec<serde_json::Value> = scoped
        .iter()
        .map(|u| {
            json!({
                "id": u.id,
                "name": u.name,
                "email": u.email,
                "role": u.role,
                "district_name": u.district_name,
                "village_name": u.village_name,
                "phone": u.phone,
                "position_title": u.position_title,
                "avatar_path": u.avatar_path,
                "is_active": u.is_active,
                "last_login_label": u.last_login_at.map(format_timestamp_id_wib).unwrap_or_else(|| "Belum Pernah Login".to_owned()),
            })
        })
        .collect();

    Ok(inertia::render(
        "Admin/Users/OperatorDirectory",
        props! {
            operators,
            stats => json!({
                "total": total,
                "phone_complete": phone_complete,
                "phone_missing": total.saturating_sub(phone_complete),
                "kecamatan_count": scoped.iter().filter(|u| u.role == "admin_kecamatan").count(),
                "pekon_count": scoped.iter().filter(|u| u.role == "admin_pekon").count(),
                "sppg_count": scoped.iter().filter(|u| u.role == "pengelola_sppg").count(),
            }),
            actorRole => user.role,
            actorDistrict => user.district_name,
        },
    ))
}

/// Export Excel Identitas Operator:
/// - Super Admin: 3 Tab (Admin Kecamatan, Admin Pekon, Pengelola SPPG)
/// - Admin Kecamatan: 1 Tab (Admin Pekon wilayah kecamatannya)
pub async fn export_operator_identities_excel(
    Authenticated(user): Authenticated<User>,
) -> laravel::Result<Response> {
    if !matches!(user.role.as_str(), "super_admin" | "admin_kecamatan") {
        laravel::abort!(403);
    }

    let all_users = User::query()
        .filter(User::deleted_at.is_null())
        .order_by(User::district_name.asc())
        .order_by(User::village_name.asc())
        .order_by(User::name.asc())
        .get()
        .await?;

    let scoped: Vec<User> = if user.role == "super_admin" {
        all_users
            .into_iter()
            .filter(|u| matches!(u.role.as_str(), "admin_kecamatan" | "admin_pekon" | "pengelola_sppg"))
            .collect()
    } else {
        let my_dist = user
            .district_name
            .as_deref()
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        all_users
            .into_iter()
            .filter(|u| {
                matches!(u.role.as_str(), "admin_pekon" | "pengelola_sppg")
                    && u.district_name
                        .as_deref()
                        .unwrap_or("")
                        .trim()
                        .to_ascii_lowercase()
                        == my_dist
            })
            .collect()
    };

    let today: String = laravel::now().to_string().chars().take(10).collect();
    let scope_label = if user.role == "super_admin" {
        "Seluruh Kabupaten Pringsewu (Admin Kecamatan, Admin Pekon &amp; Pengelola SPPG)".to_owned()
    } else {
        format!(
            "Operator Pekon &amp; Pengelola SPPG Kecamatan {}",
            xml_esc(user.district_name.as_deref().unwrap_or("-"))
        )
    };

    let build_identity_rows = |list: &[&User]| -> String {
        let mut out = String::new();
        for (idx, u) in list.iter().enumerate() {
            let style = if idx % 2 == 1 { "RowAlt" } else { "RowStd" };
            let phone_val = u
                .phone
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("Belum Diisi");
            let contact_status = if phone_val == "Belum Diisi" {
                "BELUM LENGKAP"
            } else {
                "LENGKAP"
            };
            let status_lbl = if u.is_active { "AKTIF" } else { "NONAKTIF" };
            let last_login = u
                .last_login_at
                .map(format_timestamp_id_wib)
                .unwrap_or_else(|| "Belum Pernah Login".to_owned());

            out.push_str(&format!(
                r##"<Row ss:Height="22">
  <Cell ss:StyleID="{style}Center"><Data ss:Type="Number">{no}</Data></Cell>
  <Cell ss:StyleID="{style}"><Data ss:Type="String">{name}</Data></Cell>
  <Cell ss:StyleID="{style}"><Data ss:Type="String">{pos}</Data></Cell>
  <Cell ss:StyleID="{style}Mono"><Data ss:Type="String">{email}</Data></Cell>
  <Cell ss:StyleID="{style}Mono"><Data ss:Type="String">{phone}</Data></Cell>
  <Cell ss:StyleID="{style}"><Data ss:Type="String">{dist}</Data></Cell>
  <Cell ss:StyleID="{style}"><Data ss:Type="String">{vil}</Data></Cell>
  <Cell ss:StyleID="{style}Center"><Data ss:Type="String">{cstat}</Data></Cell>
  <Cell ss:StyleID="{style}Center"><Data ss:Type="String">{status}</Data></Cell>
  <Cell ss:StyleID="{style}Center"><Data ss:Type="String">{last}</Data></Cell>
</Row>
"##,
                no = idx + 1,
                name = xml_esc(&u.name),
                pos = xml_esc(u.position_title.as_deref().unwrap_or("-")),
                email = xml_esc(&u.email),
                phone = xml_esc(phone_val),
                dist = xml_esc(u.district_name.as_deref().unwrap_or("-")),
                vil = xml_esc(u.village_name.as_deref().unwrap_or("-")),
                cstat = contact_status,
                status = status_lbl,
                last = xml_esc(&last_login),
            ));
        }
        out
    };

    let build_sheet = |sheet_name: &str, heading: &str, list: &[&User]| -> String {
        let rows = build_identity_rows(list);
        format!(
            r##" <Worksheet ss:Name="{sheet_name}">
  <Table>
   <Column ss:Width="36"/>
   <Column ss:Width="185"/>
   <Column ss:Width="145"/>
   <Column ss:Width="220"/>
   <Column ss:Width="135"/>
   <Column ss:Width="115"/>
   <Column ss:Width="130"/>
   <Column ss:Width="105"/>
   <Column ss:Width="75"/>
   <Column ss:Width="165"/>
   <Row ss:Height="26">
    <Cell ss:MergeAcross="9" ss:StyleID="Title"><Data ss:Type="String">{heading}</Data></Cell>
   </Row>
   <Row ss:Height="20">
    <Cell ss:MergeAcross="9" ss:StyleID="Subtitle"><Data ss:Type="String">Cakupan: {scope_label} | Tanggal Unduh: {today} | Total Data: {cnt}</Data></Cell>
   </Row>
   <Row ss:Height="10"/>
   <Row ss:Height="26">
    <Cell ss:StyleID="Header"><Data ss:Type="String">No</Data></Cell>
    <Cell ss:StyleID="Header"><Data ss:Type="String">Nama Lengkap / Operator</Data></Cell>
    <Cell ss:StyleID="Header"><Data ss:Type="String">Jabatan / Unit</Data></Cell>
    <Cell ss:StyleID="Header"><Data ss:Type="String">Email Login</Data></Cell>
    <Cell ss:StyleID="Header"><Data ss:Type="String">No. HP / WhatsApp</Data></Cell>
    <Cell ss:StyleID="Header"><Data ss:Type="String">Kecamatan</Data></Cell>
    <Cell ss:StyleID="Header"><Data ss:Type="String">Pekon / Kelurahan</Data></Cell>
    <Cell ss:StyleID="Header"><Data ss:Type="String">Kelengkapan WA</Data></Cell>
    <Cell ss:StyleID="Header"><Data ss:Type="String">Status</Data></Cell>
    <Cell ss:StyleID="Header"><Data ss:Type="String">Login Terakhir (WIB)</Data></Cell>
   </Row>
   {rows}
  </Table>
 </Worksheet>
"##,
            cnt = list.len(),
        )
    };

    let kec_list: Vec<&User> = scoped.iter().filter(|u| u.role == "admin_kecamatan").collect();
    let pekon_list: Vec<&User> = scoped.iter().filter(|u| u.role == "admin_pekon").collect();
    let sppg_list: Vec<&User> = scoped.iter().filter(|u| u.role == "pengelola_sppg").collect();

    let worksheets_xml = if user.role == "super_admin" {
        format!(
            "{}{}{}",
            build_sheet(
                "Admin Kecamatan",
                "IDENTITAS OPERATOR ADMIN KECAMATAN — KABUPATEN PRINGSEWU",
                &kec_list
            ),
            build_sheet(
                "Admin Pekon",
                "IDENTITAS OPERATOR ADMIN PEKON / KELURAHAN — KABUPATEN PRINGSEWU",
                &pekon_list
            ),
            build_sheet(
                "Pengelola SPPG",
                "IDENTITAS PENGELOLA DAPUR SPPG (MBG) — KABUPATEN PRINGSEWU",
                &sppg_list
            ),
        )
    } else {
        format!(
            "{}{}",
            build_sheet(
                "Admin Pekon",
                "IDENTITAS OPERATOR ADMIN PEKON / KELURAHAN — WILAYAH KECAMATAN",
                &pekon_list
            ),
            build_sheet(
                "Pengelola SPPG",
                "IDENTITAS PENGELOLA DAPUR SPPG (MBG) — WILAYAH KECAMATAN",
                &sppg_list
            ),
        )
    };

    let xml = format!(
        r##"<?xml version="1.0" encoding="UTF-8"?>
<?mso-application progid="Excel.Sheet"?>
<Workbook xmlns="urn:schemas-microsoft-com:office:spreadsheet"
 xmlns:o="urn:schemas-microsoft-com:office:office"
 xmlns:x="urn:schemas-microsoft-com:office:excel"
 xmlns:ss="urn:schemas-microsoft-com:office:spreadsheet">
 <Styles>
  <Style ss:ID="Title">
   <Font ss:FontName="Calibri" ss:Size="14" ss:Bold="1" ss:Color="#024425"/>
   <Alignment ss:Horizontal="Left" ss:Vertical="Center"/>
  </Style>
  <Style ss:ID="Subtitle">
   <Font ss:FontName="Calibri" ss:Size="10" ss:Italic="1" ss:Color="#475569"/>
   <Alignment ss:Horizontal="Left" ss:Vertical="Center"/>
  </Style>
  <Style ss:ID="Header">
   <Font ss:FontName="Calibri" ss:Size="10" ss:Bold="1" ss:Color="#FFFFFF"/>
   <Interior ss:Color="#024425" ss:Pattern="Solid"/>
   <Alignment ss:Horizontal="Center" ss:Vertical="Center" ss:WrapText="1"/>
   <Borders>
    <Border ss:Position="Bottom" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#024425"/>
    <Border ss:Position="Top" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#024425"/>
    <Border ss:Position="Left" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#065F46"/>
    <Border ss:Position="Right" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#065F46"/>
   </Borders>
  </Style>
  <Style ss:ID="RowStd">
   <Font ss:FontName="Calibri" ss:Size="10" ss:Color="#0F172A"/>
   <Alignment ss:Vertical="Center" ss:WrapText="1"/>
   <Borders><Border ss:Position="Bottom" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#E2E8F0"/></Borders>
  </Style>
  <Style ss:ID="RowStdCenter">
   <Font ss:FontName="Calibri" ss:Size="10" ss:Color="#0F172A"/>
   <Alignment ss:Horizontal="Center" ss:Vertical="Center"/>
   <Borders><Border ss:Position="Bottom" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#E2E8F0"/></Borders>
  </Style>
  <Style ss:ID="RowStdMono">
   <Font ss:FontName="Consolas" ss:Size="9.5" ss:Color="#024425"/>
   <Alignment ss:Vertical="Center"/>
   <Borders><Border ss:Position="Bottom" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#E2E8F0"/></Borders>
  </Style>
  <Style ss:ID="RowAlt">
   <Font ss:FontName="Calibri" ss:Size="10" ss:Color="#0F172A"/>
   <Interior ss:Color="#F8FAFC" ss:Pattern="Solid"/>
   <Alignment ss:Vertical="Center" ss:WrapText="1"/>
   <Borders><Border ss:Position="Bottom" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#E2E8F0"/></Borders>
  </Style>
  <Style ss:ID="RowAltCenter">
   <Font ss:FontName="Calibri" ss:Size="10" ss:Color="#0F172A"/>
   <Interior ss:Color="#F8FAFC" ss:Pattern="Solid"/>
   <Alignment ss:Horizontal="Center" ss:Vertical="Center"/>
   <Borders><Border ss:Position="Bottom" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#E2E8F0"/></Borders>
  </Style>
  <Style ss:ID="RowAltMono">
   <Font ss:FontName="Consolas" ss:Size="9.5" ss:Color="#024425"/>
   <Interior ss:Color="#F8FAFC" ss:Pattern="Solid"/>
   <Alignment ss:Vertical="Center"/>
   <Borders><Border ss:Position="Bottom" ss:LineStyle="Continuous" ss:Weight="1" ss:Color="#E2E8F0"/></Borders>
  </Style>
 </Styles>
{worksheets_xml}</Workbook>"##
    );

    let mut res = Response::new(xml);
    res.headers_mut().insert(
        header::CONTENT_TYPE,
        "application/vnd.ms-excel; charset=utf-8".parse().unwrap(),
    );
    res.headers_mut().insert(
        header::CONTENT_DISPOSITION,
        format!("attachment; filename=\"Identitas_Operator_BAPPERIDA_Pringsewu_{today}.xls\"")
            .parse()
            .unwrap(),
    );
    Ok(res)
}

fn can_manage_target(actor: &User, target: &User) -> bool {
    if actor.role == "super_admin" {
        return true;
    }
    if actor.role == "admin_kecamatan" {
        let my_dist = actor
            .district_name
            .as_deref()
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        let target_dist = target
            .district_name
            .as_deref()
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        return matches!(target.role.as_str(), "admin_pekon" | "pengelola_sppg")
            && !my_dist.is_empty()
            && my_dist == target_dist;
    }
    false
}

fn slugify_id(raw: &str) -> String {
    let mut out = String::new();
    for ch in raw.to_ascii_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
        }
    }
    if out.is_empty() {
        "wilayah".to_owned()
    } else {
        out
    }
}

fn format_timestamp_id_wib(ts: laravel::time::Timestamp) -> String {
    let wib_secs = ts.as_second() + 7 * 3600;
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

    let bulan = match m {
        1 => "Januari",
        2 => "Februari",
        3 => "Maret",
        4 => "April",
        5 => "Mei",
        6 => "Juni",
        7 => "Juli",
        8 => "Agustus",
        9 => "September",
        10 => "Oktober",
        11 => "November",
        12 => "Desember",
        _ => "",
    };

    format!("{d:02} {bulan} {year}, {hour:02}:{minute:02} WIB")
}

fn xml_esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn normalize_role(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "super_admin" => "super_admin",
        "admin_kecamatan" => "admin_kecamatan",
        "admin_pekon" => "admin_pekon",
        "pengelola_sppg" => "pengelola_sppg",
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
