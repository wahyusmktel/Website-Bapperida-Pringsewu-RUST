use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use hmac::{Hmac, Mac};
use laravel::prelude::*;
use rand::Rng;
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use subtle::ConstantTimeEq;

type HmacSha256 = Hmac<Sha256>;

const SESSION_KEY: &str = "bapperida_admin_captcha_v1";
const TTL_SECONDS: i64 = 180;
const CHARSET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
const CODE_LEN: usize = 6;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CaptchaPayload {
    pub image: String,
    pub token: String,
    pub expires_in: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredChallenge {
    hash: String,
    nonce: String,
    ip: String,
    expires_at: i64,
}

pub enum VerifyResult {
    Valid,
    Invalid(&'static str),
}

pub fn generate(session: &Session, client_ip: &str) -> CaptchaPayload {
    generate_for(session, SESSION_KEY, client_ip)
}

pub fn generate_for(session: &Session, session_key: &str, client_ip: &str) -> CaptchaPayload {
    let mut rng = rand::rng();
    let code: String = (0..CODE_LEN)
        .map(|_| CHARSET[rng.random_range(0..CHARSET.len())] as char)
        .collect();

    let nonce_bytes: [u8; 16] = rng.random();
    let nonce: String = nonce_bytes.iter().map(|b| format!("{b:02x}")).collect();
    let now_ts: laravel::time::Timestamp = laravel::now().into();
    let now_secs = now_ts.as_second();

    let stored = StoredChallenge {
        hash: compute_hmac(&code, &nonce),
        nonce: nonce.clone(),
        ip: client_ip.to_owned(),
        expires_at: now_secs + TTL_SECONDS,
    };

    session.put(session_key, stored);

    CaptchaPayload {
        image: render_svg_data_uri(&code),
        token: nonce,
        expires_in: TTL_SECONDS,
    }
}

pub fn verify(session: &Session, client_ip: &str, input: &str, token: &str) -> VerifyResult {
    verify_for(session, SESSION_KEY, client_ip, input, token)
}

pub fn verify_for(
    session: &Session,
    session_key: &str,
    client_ip: &str,
    input: &str,
    token: &str,
) -> VerifyResult {
    let Some(stored) = session.pull::<StoredChallenge>(session_key) else {
        return VerifyResult::Invalid(
            "Sesi kode keamanan telah kedaluwarsa. Silakan muat ulang CAPTCHA.",
        );
    };

    let now_ts: laravel::time::Timestamp = laravel::now().into();
    if now_ts.as_second() > stored.expires_at {
        return VerifyResult::Invalid(
            "Kode CAPTCHA telah melewati batas waktu (3 menit). Silakan muat ulang.",
        );
    }

    if stored.nonce.as_bytes().ct_eq(token.as_bytes()).unwrap_u8() != 1 {
        return VerifyResult::Invalid(
            "Token validasi CAPTCHA tidak cocok. Silakan muat ulang halaman.",
        );
    }

    if stored.ip.as_bytes().ct_eq(client_ip.as_bytes()).unwrap_u8() != 1 {
        return VerifyResult::Invalid(
            "Perubahan jaringan terdeteksi pada sesi keamanan. Silakan muat ulang CAPTCHA.",
        );
    }

    let normalized: String = input
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| c.to_ascii_uppercase())
        .collect();
    let actual_hash = compute_hmac(&normalized, token);

    if stored.hash.as_bytes().ct_eq(actual_hash.as_bytes()).unwrap_u8() != 1 {
        return VerifyResult::Invalid(
            "Kode CAPTCHA yang Anda masukkan salah. Silakan coba lagi.",
        );
    }

    VerifyResult::Valid
}

fn compute_hmac(code: &str, nonce: &str) -> String {
    let cfg = laravel::config();
    let secret = cfg
        .app
        .key
        .as_deref()
        .unwrap_or("bapperida-pringsewu-fallback-key");
    let mut mac =
        HmacSha256::new_from_slice(secret.as_bytes()).expect("HMAC accepts key of any size");
    mac.update(code.to_ascii_uppercase().as_bytes());
    mac.update(b"|");
    mac.update(nonce.as_bytes());
    mac.finalize()
        .into_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn render_svg_data_uri(code: &str) -> String {
    let mut rng = rand::rng();
    let width = 210;
    let height = 56;

    let mut noise_lines = String::new();
    for i in 0..6 {
        let x1 = rng.random_range(0..=50);
        let y1 = rng.random_range(5..=height - 5);
        let cx = rng.random_range(60..=150);
        let cy = rng.random_range(0..=height);
        let x2 = rng.random_range(160..=width);
        let y2 = rng.random_range(5..=height - 5);
        let color = if i % 2 == 0 { "#006c3a" } else { "#024425" };
        let opacity = rng.random_range(18..=34) as f32 / 100.0;
        let stroke_w = rng.random_range(10..=18) as f32 / 10.0;
        noise_lines.push_str(&format!(
            r#"<path d="M{x1} {y1} Q {cx} {cy}, {x2} {y2}" fill="none" stroke="{color}" stroke-width="{stroke_w:.1}" opacity="{opacity:.2}" />"#
        ));
    }

    let mut noise_dots = String::new();
    for i in 0..32 {
        let cx = rng.random_range(4..=width - 4);
        let cy = rng.random_range(4..=height - 4);
        let r = rng.random_range(8..=18) as f32 / 10.0;
        let color = if i % 2 == 0 { "#006c3a" } else { "#024425" };
        let opacity = rng.random_range(16..=35) as f32 / 100.0;
        noise_dots.push_str(&format!(
            r#"<circle cx="{cx}" cy="{cy}" r="{r:.1}" fill="{color}" opacity="{opacity:.2}" />"#
        ));
    }

    let mut letters = String::new();
    for (idx, ch) in code.chars().enumerate() {
        let x = 22 + (idx as i32 * 29) + rng.random_range(-3..=3);
        let y = rng.random_range(35..=42);
        let rotate = rng.random_range(-16..=16);
        let font_size = rng.random_range(24..=28);
        let color = if idx % 2 == 0 { "#024425" } else { "#006c3a" };
        letters.push_str(&format!(
            r#"<text x="{x}" y="{y}" font-family="'Plus Jakarta Sans', 'Segoe UI', Arial, sans-serif" font-size="{font_size}" font-weight="800" fill="{color}" transform="rotate({rotate} {x} {y})" letter-spacing="1">{ch}</text>"#
        ));
    }

    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}">
  <defs>
    <linearGradient id="bg" x1="0%" y1="0%" x2="100%" y2="100%">
      <stop offset="0%" stop-color="#f0fdf4"/>
      <stop offset="100%" stop-color="#ecfdf5"/>
    </linearGradient>
    <pattern id="grid" width="14" height="14" patternUnits="userSpaceOnUse">
      <path d="M 14 0 L 0 0 0 14" fill="none" stroke="#006c3a" stroke-opacity="0.08" stroke-width="1"/>
    </pattern>
  </defs>
  <rect width="100%" height="100%" fill="url(#bg)"/>
  <rect width="100%" height="100%" fill="url(#grid)"/>
  {noise_dots}
  {noise_lines}
  {letters}
</svg>"##
    );

    format!("data:image/svg+xml;base64,{}", BASE64.encode(svg.as_bytes()))
}
