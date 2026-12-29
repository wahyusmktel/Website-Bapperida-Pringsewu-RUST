mod handle_inertia_requests;

use laravel::http::{Next, header, middleware};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{ActivityLog, User};

pub use handle_inertia_requests::HandleInertiaRequests;

/// OWASP Government-Grade Security Headers Middleware
/// Melindungi seluruh response portal dari Clickjacking, MIME-Sniffing, XSS, & kebocoran Referrer.
#[middleware]
pub async fn security_headers(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    let headers = response.headers_mut();

    headers.insert(header::X_FRAME_OPTIONS, "SAMEORIGIN".parse().unwrap());
    headers.insert(header::X_CONTENT_TYPE_OPTIONS, "nosniff".parse().unwrap());
    headers.insert(
        header::REFERRER_POLICY,
        "strict-origin-when-cross-origin".parse().unwrap(),
    );
    headers.insert(
        header::HeaderName::from_static("x-xss-protection"),
        "1; mode=block".parse().unwrap(),
    );
    headers.insert(
        header::HeaderName::from_static("permissions-policy"),
        "camera=(), microphone=(), geolocation=(self), payment=()"
            .parse()
            .unwrap(),
    );
    headers.insert(
        header::HeaderName::from_static("cross-origin-opener-policy"),
        "same-origin".parse().unwrap(),
    );

    response
}

/// Defense-in-Depth RBAC Middleware:
/// Hanya `super_admin` yang diizinkan mengakses modul CMS/manajemen portal.
/// Role `admin_pekon` dan `admin_kecamatan` otomatis ditolak (HTTP 403 Forbidden)
/// dan setiap percobaan bypass URL dicatat permanen ke `activity_logs` (Audit ISO).
#[middleware]
pub async fn require_super_admin(request: Request, next: Next) -> laravel::Result<Response> {
    let user_opt = request.user::<User>().await.ok().flatten();
    match user_opt {
        Some(user) if user.role == "super_admin" => Ok(next.run(request).await),
        Some(user) => {
            let path = request.uri().path().to_owned();
            let ip = Some(request.ip().to_string());
            let ua = request.header("user-agent").map(|s| {
                let st = s.to_owned();
                if st.len() > 500 { st[..500].to_owned() } else { st }
            });
            ActivityLog::record(
                "security.unauthorized_access",
                format!(
                    "Percobaan akses tidak sah ke \"{path}\" oleh {} (role: {}).",
                    user.email, user.role
                ),
                Some(user.id),
                ip,
                ua,
                Some(json!({ "path": path, "role": user.role })),
            )
            .await;

            laravel::abort!(403)
        }
        None => laravel::abort!(403),
    }
}
