use laravel::auth::{Auth, Authenticated};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use serde_json::json;

use crate::http::handlers::{admin_dashboard, admin_musrenbang};
use crate::models::{ActivityLog, User};
use crate::services::captcha::{self, VerifyResult};

#[laravel::input]
#[validate(anyone)]
pub struct LoginInput {
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    pub email: String,
    #[validate(required)]
    pub password: Password,
    #[validate(required, min_length(6), max_length(6))]
    pub captcha_code: String,
    #[validate(required, min_length(32), max_length(32))]
    pub captcha_token: String,
    #[serde(default)]
    pub remember: bool,
    #[serde(default)]
    pub website_url: Option<String>,
}

#[laravel::auth::page(login)]
pub async fn show_login(session: Session, request: Request) -> Page {
    let ip = request.ip().to_string();
    let captcha = captcha::generate(&session, &ip);

    inertia::render("Admin/Auth/Login", props! { captcha })
}

pub async fn refresh_captcha(session: Session, request: Request) -> Json<captcha::CaptchaPayload> {
    let ip = request.ip().to_string();

    Json(captcha::generate(&session, &ip))
}

pub async fn login(
    auth: Auth<User>,
    session: Session,
    req: ValidRequest<LoginInput>,
) -> laravel::Result<Redirect> {
    let (form, request) = req.into_parts();
    let ip = request.ip().to_string();
    let user_agent = request.header("user-agent").map(|ua| {
        let s = ua.to_owned();
        if s.len() > 500 { s[..500].to_owned() } else { s }
    });

    // Layer 1: Anti-bot honeypot check
    if form.website_url.as_deref().is_some_and(|v| !v.trim().is_empty()) {
        ActivityLog::record(
            "auth.bot_honeypot",
            format!("Aktivitas bot terdeteksi melalui honeypot dari IP {ip}."),
            None,
            Some(ip),
            user_agent,
            None,
        )
        .await;

        invalid!(email => "Permintaan tidak valid. Sistem mendeteksi aktivitas otomatis.");
    }

    // Layer 2: Cryptographic single-use CAPTCHA verification (timing-safe HMAC-SHA256)
    if let VerifyResult::Invalid(reason) =
        captcha::verify(&session, &ip, &form.captcha_code, &form.captcha_token)
    {
        ActivityLog::record(
            "auth.captcha_failed",
            format!("Verifikasi CAPTCHA gagal untuk akun {} dari IP {ip}.", form.email),
            None,
            Some(ip),
            user_agent,
            Some(json!({ "email": form.email, "reason": reason })),
        )
        .await;

        invalid!(captcha_code => reason);
    }

    // Layer 3: Account lockout verification before password check
    let candidate = User::query()
        .filter(User::email.eq(&form.email))
        .first()
        .await?;

    let now_ts: laravel::time::Timestamp = laravel::now().into();
    if let Some(ref c) = candidate
        && let Some(locked_until) = c.locked_until
        && locked_until > now_ts
    {
        let remaining_secs = locked_until.as_second() - now_ts.as_second();
        let minutes = ((remaining_secs + 59) / 60).max(1);

        ActivityLog::record(
            "auth.locked_attempt",
            format!("Percobaan masuk pada akun terkunci: {}.", c.email),
            Some(c.id),
            Some(ip),
            user_agent,
            None,
        )
        .await;

        invalid!(email => format!(
            "Akun sementara dikunci demi keamanan. Silakan coba kembali dalam {minutes} menit."
        ));
    }

    // Layer 4: Password verification
    let Some(mut user) = auth.validate(&form.email, &form.password).await? else {
        if let Some(mut c) = candidate {
            let next_attempts = c.failed_login_attempts + 1;
            if next_attempts >= 5 {
                let lock_until = laravel::now() + 15.minutes();
                let _ = update!(c {
                    failed_login_attempts: 0,
                    locked_until: Some(lock_until),
                })
                .await;

                ActivityLog::record(
                    "auth.account_locked",
                    format!(
                        "Akun {} dikunci otomatis selama 15 menit setelah 5 kali gagal login.",
                        c.email
                    ),
                    Some(c.id),
                    Some(ip.clone()),
                    user_agent.clone(),
                    None,
                )
                .await;
            } else {
                let _ = update!(c {
                    failed_login_attempts: next_attempts,
                })
                .await;
            }
        }

        ActivityLog::record(
            "auth.failed",
            format!("Percobaan login gagal untuk akun {}.", form.email),
            None,
            Some(ip),
            user_agent,
            Some(json!({ "email": form.email })),
        )
        .await;

        invalid!(email => "Email atau kata sandi yang Anda masukkan tidak cocok dengan data kami.");
    };

    // Layer 5: Active status check
    if !user.is_active {
        ActivityLog::record(
            "auth.suspended_attempt",
            format!("Akun nonaktif mencoba login: {}.", user.email),
            Some(user.id),
            Some(ip),
            user_agent,
            None,
        )
        .await;

        invalid!(email => "Akun administrator Anda sedang dinonaktifkan. Silakan hubungi Super Administrator.");
    }

    // Layer 6: Session regeneration + remember cookie + ISO login audit metadata
    let _ = update!(user {
        failed_login_attempts: 0,
        locked_until: None::<laravel::time::Timestamp>,
        last_login_at: Some(laravel::now()),
        last_login_ip: Some(ip.clone()),
        last_login_user_agent: user_agent.clone(),
        updated_by: Some(user.id),
    })
    .await;

    auth.login(&user).remember(form.remember).await?;

    ActivityLog::record(
        "auth.login",
        format!(
            "Administrator {} ({}) berhasil masuk ke sistem.",
            user.name, user.email
        ),
        Some(user.id),
        Some(ip),
        user_agent,
        Some(json!({ "remember": form.remember })),
    )
    .await;

    if user.role == "admin_pekon" || user.role == "admin_kecamatan" {
        return Ok(Redirect::intended(admin_musrenbang::index, ()));
    }

    Ok(Redirect::intended(admin_dashboard::index, ()))
}

pub async fn logout(
    auth: Auth<User>,
    Authenticated(user): Authenticated<User>,
    request: Request,
) -> laravel::Result<Redirect> {
    let ip = Some(request.ip().to_string());
    let user_agent = request.header("user-agent").map(str::to_owned);

    ActivityLog::record(
        "auth.logout",
        format!("Administrator {} keluar dari sistem.", user.name),
        Some(user.id),
        ip,
        user_agent,
        None,
    )
    .await;

    auth.logout().await?;

    Ok(redirect!(show_login))
}
