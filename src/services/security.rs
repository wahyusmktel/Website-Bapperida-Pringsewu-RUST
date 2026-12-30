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
        "document.queryselector",
        "document.getelementby",
        "document.createelement",
        "document.body",
        "document.head",
        "window.location",
        "window.open(",
        "dispatchevent(",
        "addeventlistener(",
        "console.log(",
        "console.error(",
        "console.warn(",
        "localstorage.",
        "sessionstorage.",
        "xmlhttprequest",
        "fetch(",
        "innerhtml",
        "outerhtml",
        "insertadjacenthtml",
        "settimeout(",
        "setinterval(",
        "newfunction(",
        "newevent(",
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

/// Deteksi aktif spam komentar/konten terlarang khas portal pemerintahan Indonesia:
/// 1. Judi Online (Judol / Slot Gacor / Togel / Casino) — termasuk obfuskasi leetspeak & spasi/titik
/// 2. Obat Kuat, Produk Dewasa, Obat Aborsi & Konten Pornografi
/// 3. Pinjol Ilegal & Spam Tautan Promosi Eksternal
pub fn detect_spam_or_prohibited_content(
    input: &str,
    block_external_links: bool,
) -> Option<&'static str> {
    if input.trim().is_empty() {
        return None;
    }

    let lowered = input.replace('\0', "").to_ascii_lowercase();

    // Normalisasi leetspeak (0->o, 1->i, 3->e, 4->a, 5->s, 7->t, @->a, $->s)
    let leet_decoded: String = lowered
        .chars()
        .map(|c| match c {
            '0' => 'o',
            '1' => 'i',
            '3' => 'e',
            '4' => 'a',
            '5' => 's',
            '7' => 't',
            '@' => 'a',
            '$' => 's',
            _ => c,
        })
        .collect();

    // Hapus semua pemisah (spasi, titik, strip, underscore) untuk menangkap obfuskasi seperti "s.l.o.t g-a-c-o-r"
    let compact_alpha: String = leet_decoded
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .collect();

    let compact_alnum: String = lowered
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect();

    // 1. Spam Judi Online (Judol / Slot / Togel / Casino)
    const JUDOL_PATTERNS: &[&str] = &[
        "slotgacor",
        "gacor",
        "maxwin",
        "judol",
        "judionline",
        "situsjudi",
        "bandartogel",
        "togelonline",
        "togelhongkong",
        "togelsingapore",
        "togelsydney",
        "keluarantogel",
        "prediksitogel",
        "situsgacor",
        "situsslot",
        "agengacor",
        "agenslot",
        "bonusnewmember",
        "depositpulsa",
        "tanpapotongan",
        "rtplive",
        "rtpslot",
        "bocoranrtp",
        "polagacor",
        "polazeus",
        "kakekzeus",
        "olympusmaxwin",
        "pragmaticplay",
        "pgsoft",
        "mahjongways",
        "scatterhitam",
        "linkalternatif",
        "sabungayam",
        "casinoonline",
        "livecasino",
        "pokeronline",
        "sbobet",
        "mixparlay",
        "taruhanbola",
        "judibola",
        "jackpotbesar",
        "antirungkad",
        "rungkad",
        "daftarvip",
        "slotonline",
        "mainkansekarang",
        "wdcepat",
        "pastibayar",
    ];
    for pat in JUDOL_PATTERNS {
        if compact_alpha.contains(pat) {
            return Some("Spam Judi Online (Judol / Slot / Togel)");
        }
    }

    const JUDOL_BRAND_NUMS: &[&str] = &[
        "slot88", "slot77", "slot777", "slot138", "slot303", "gacor88", "gacor77",
        "gacor138", "gacor303", "zeus138", "zeus88", "hoki88", "cuan88", "jp88",
        "depo5k", "depo10k", "depo20k", "depo25k", "toto88", "toto4d", "togel4d",
    ];
    for pat in JUDOL_BRAND_NUMS {
        if compact_alnum.contains(pat) {
            return Some("Spam Judi Online (Judol / Slot / Togel)");
        }
    }

    // 2. Spam Obat Kuat, Obat Aborsi, Situs & Konten Pornografi
    const ADULT_DRUG_PATTERNS: &[&str] = &[
        "obatkuat",
        "jualobatkuat",
        "obattahanlama",
        "pembesarpenis",
        "pembesaralatvital",
        "alatvital",
        "viagra",
        "cialis",
        "hammerofthor",
        "vimax",
        "titangel",
        "klgpil",
        "obatperangsang",
        "obatbius",
        "obattidur",
        "obataborsi",
        "cytotec",
        "gastrul",
        "penggugurkandungan",
        "ejakulasidini",
        // Situs & konten pornografi / dewasa
        "videoporno",
        "situsporno",
        "filmporno",
        "pornografi",
        "pornhub",
        "xvideos",
        "xnxx",
        "xhamster",
        "redtube",
        "youporn",
        "onlyfans",
        "chaturbate",
        "stripchat",
        "bongacams",
        "livejasmin",
        "javhd",
        "javsubindo",
        "nontonbokep",
        "bokepindo",
        "bokepjepang",
        "bokepbarat",
        "bokepviral",
        "bokep",
        "simontok",
        "nekopoi",
        "hentai",
        "sexvideo",
        "sextape",
        "ngentot",
        "memek",
        "kontol",
        "bugil",
        "telanjang",
        "openbo",
        "cewekbo",
        "jasavcs",
        "vcsbugil",
        "pijatplus",
    ];
    for pat in ADULT_DRUG_PATTERNS {
        if compact_alpha.contains(pat) {
            return Some("Spam Obat Kuat / Situs Pornografi / Konten Dewasa");
        }
    }

    const ADULT_DOMAIN_MARKERS: &[&str] = &[".xxx", ".porn", ".sex", ".adult", ".cam/"];
    for marker in ADULT_DOMAIN_MARKERS {
        if lowered.contains(marker) {
            return Some("Spam Situs Pornografi / Konten Dewasa");
        }
    }

    // 3. Pinjol Ilegal & Spam Promosi Tautan Eksternal
    const ILLEGAL_PROMO_PATTERNS: &[&str] = &[
        "pinjolilegal",
        "jokipinjol",
        "galbaypinjol",
        "hackslot",
        "jasawebsitejudi",
        "backlinkjudi",
    ];
    for pat in ILLEGAL_PROMO_PATTERNS {
        if compact_alpha.contains(pat) {
            return Some("Spam Promosi Ilegal");
        }
    }

    if block_external_links {
        const SPAM_LINK_MARKERS: &[&str] = &[
            "http://",
            "https://",
            "www.",
            "bit.ly/",
            "tinyurl.com/",
            "s.id/",
            "t.me/",
            "wa.me/",
            ".xyz/",
            ".vip/",
            ".bet/",
            ".casino",
            ".top/",
        ];
        for marker in SPAM_LINK_MARKERS {
            if lowered.contains(marker) {
                return Some("Spam Tautan Eksternal Tidak Diizinkan");
            }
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
