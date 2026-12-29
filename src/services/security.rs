use laravel::prelude::Request;
use serde_json::json;

use crate::models::ActivityLog;

/// Deteksi aktif payload serangan (XSS, Script Injection, SQL Injection, SSTI, Path Traversal).
/// Mengembalikan nama kategori ancaman jika ditemukan pola berbahaya.
pub fn detect_malicious_payload(input: &str) -> Option<&'static str> {
    if input.trim().is_empty() {
        return None;
    }

    // Normalisasi: huruf kecil + hilangkan null byte & whitespace berlebih untuk deteksi obfuskasi
    let lowered = input.replace('\0', "").to_ascii_lowercase();
    let compact: String = lowered
        .chars()
        .filter(|c| !c.is_whitespace() && !c.is_control())
        .collect();

    // 1. XSS & HTML/JS Script Injection
    const XSS_PATTERNS: &[&str] = &[
        "<script",
        "</script",
        "javascript:",
        "vbscript:",
        "data:text/html",
        "data:application/javascript",
        "<iframe",
        "<object",
        "<embed",
        "<applet",
        "<svg",
        "<math",
        "<form",
        "<meta",
        "<link",
        "<base",
        "onerror=",
        "onload=",
        "onclick=",
        "onmouseover=",
        "onfocus=",
        "onblur=",
        "onchange=",
        "onsubmit=",
        "onmouseenter=",
        "onanimationstart=",
        "document.cookie",
        "document.write",
        "document.domain",
        "window.location",
        "eval(",
        "alert(",
        "prompt(",
        "confirm(",
        "fromcharcode",
        "expression(",
        "srcdoc=",
    ];
    for pat in XSS_PATTERNS {
        if compact.contains(pat) || lowered.contains(pat) {
            return Some("XSS / Script Injection");
        }
    }

    // 2. SQL Injection Probes
    const SQLI_PATTERNS: &[&str] = &[
        "union select",
        "union all select",
        "drop table",
        "drop database",
        "truncate table",
        "delete from ",
        "insert into ",
        "information_schema",
        "benchmark(",
        "sleep(",
        "waitfor delay",
        "pg_sleep(",
        "' or '1'='1",
        "\" or \"1\"=\"1",
        "' or 1=1",
        "or 1=1--",
        "or 1=1#",
        "';--",
        "xp_cmdshell",
        "load_file(",
        "into outfile",
    ];
    for pat in SQLI_PATTERNS {
        if lowered.contains(pat) {
            return Some("SQL Injection Probe");
        }
    }

    // 3. Server-Side Template Injection (SSTI) / PHP / Command Injection / Path Traversal
    const INJECTION_PATTERNS: &[&str] = &[
        "{{",
        "}}",
        "{%",
        "%}",
        "${",
        "<?php",
        "<?=",
        "../",
        "..\\",
        "/etc/passwd",
        "cmd.exe",
        "powershell.exe",
        "/bin/sh",
        "/bin/bash",
    ];
    for pat in INJECTION_PATTERNS {
        if lowered.contains(pat) || compact.contains(pat) {
            return Some("Template / Command Injection");
        }
    }

    None
}

/// Sanitasi ketat teks satu baris (menghapus tag HTML/XML, karakter kontrol, dan Trojan-Source BiDi Unicode)
pub fn strict_sanitize_plain(raw: &str, max_len: usize) -> String {
    let stripped = strip_all_html_tags(raw);
    stripped
        .chars()
        .filter(|&c| !is_dangerous_char(c) && !c.is_control())
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(max_len)
        .collect()
}

/// Sanitasi ketat teks multi-baris (komentar, saran IKM) dengan mempertahankan baris baru yang aman
pub fn strict_sanitize_multiline(raw: &str, max_len: usize) -> String {
    let stripped = strip_all_html_tags(raw);
    stripped
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .chars()
        .filter(|&c| !is_dangerous_char(c) && (c == '\n' || !c.is_control()))
        .collect::<String>()
        .trim()
        .chars()
        .take(max_len)
        .collect()
}

fn strip_all_html_tags(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut in_tag = false;
    for ch in input.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => {
                in_tag = false;
            }
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out.replace('<', "").replace('>', "")
}

fn is_dangerous_char(c: char) -> bool {
    // Null byte & Unicode Bidirectional Override (Trojan Source) + zero-width spoofing
    matches!(
        c,
        '\0' | '\u{202A}'
            ..='\u{202E}'
            | '\u{2066}'..='\u{2069}'
            | '\u{200B}'..='\u{200F}'
            | '\u{FEFF}'
    )
}

/// Mencatat percobaan serangan yang diblokir ke Audit Trail ISO (`activity_logs`)
pub async fn record_blocked_attack(
    request: &Request,
    surface: &str,
    attack_type: &str,
    sample: &str,
) {
    let ip = Some(request.ip().to_string());
    let ua = request.header("user-agent").map(|s| s.chars().take(500).collect());
    let safe_sample: String = sample
        .chars()
        .filter(|c| !c.is_control())
        .take(140)
        .collect();

    ActivityLog::record(
        "security.attack_blocked",
        format!("Blokir otomatis indikasi {attack_type} pada formulir {surface}."),
        None,
        ip,
        ua,
        Some(json!({
            "surface": surface,
            "attack_type": attack_type,
            "path": request.uri().path(),
            "payload_sample": safe_sample,
        })),
    )
    .await;
}
