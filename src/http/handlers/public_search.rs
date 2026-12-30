use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;
use serde_json::json;

use crate::models::{
    Agenda, Award, NationalPriority, NewsArticle, OrganizationNode, Podcast, RegionalDocument,
    RegionalPotential, RegionalPriority, ResearchItem, SearchLog,
};
use crate::services::security;

#[derive(Debug, Clone, Serialize)]
pub struct SearchResultItem {
    pub category: String,
    pub category_key: String,
    pub title: String,
    pub snippet: String,
    pub url: String,
    pub meta: String,
    #[serde(skip_serializing)]
    pub score: i32,
}

#[laravel::query]
pub struct SearchQueryParams {
    #[serde(default)]
    pub q: Option<String>,
    #[serde(default)]
    pub search: Option<String>,
}

/// API JSON Live Search (Google-style instant dropdown preview)
pub async fn suggest(request: Request) -> laravel::Result<Json<serde_json::Value>> {
    let q = extract_query(&request).await;
    if q.chars().count() < 2 {
        return Ok(Json(json!({
            "query": q,
            "total": 0,
            "results": [],
        })));
    }

    let all = run_global_search(&q).await?;
    let total = all.len();
    record_search_audit(&request, &q, total, "live_search").await;
    let results: Vec<SearchResultItem> = all.into_iter().take(8).collect();

    Ok(Json(json!({
        "query": q,
        "total": total,
        "results": results,
    })))
}

/// Halaman Hasil Pencarian Lengkap (/pencarian?q=...)
pub async fn index(request: Request) -> laravel::Result<Page> {
    let query = extract_query(&request).await;
    let results = if query.chars().count() >= 2 {
        let all = run_global_search(&query).await?;
        record_search_audit(&request, &query, all.len(), "full_page").await;
        all
    } else {
        Vec::new()
    };

    Ok(inertia::render(
        "Public/Pencarian",
        props! {
            query,
            results,
        },
    ))
}

async fn record_search_audit(request: &Request, query: &str, results_count: usize, source: &str) {
    let ip = extract_client_ip(request);
    let location = resolve_ip_location(request, &ip);
    let ua_opt = request.header("user-agent").map(|s| {
        let st = s.to_owned();
        if st.len() > 240 { st[..240].to_owned() } else { st }
    });
    let device = detect_device_type(ua_opt.as_deref().unwrap_or(""));

    // Jangan simpan query spam judol/obat kuat ke analitik pencarian publik, catat ke Audit Keamanan
    if let Some(spam_cat) = security::detect_spam_or_prohibited_content(query, false) {
        security::record_blocked_attack(request, "pencarian_publik", spam_cat, query).await;
        return;
    }

    SearchLog::record(
        query,
        results_count,
        source,
        Some(ip),
        location,
        device,
        ua_opt,
    )
    .await;
}

fn extract_client_ip(request: &Request) -> String {
    if let Some(xff) = request.header("x-forwarded-for") {
        if let Some(first) = xff.split(',').next().map(str::trim) {
            if !first.is_empty() {
                return first.chars().take(64).collect();
            }
        }
    }
    if let Some(real_ip) = request.header("x-real-ip") {
        let trimmed = real_ip.trim();
        if !trimmed.is_empty() {
            return trimmed.chars().take(64).collect();
        }
    }
    request.ip().to_string()
}

fn resolve_ip_location(request: &Request, ip: &str) -> String {
    // Jika berada di balik Cloudflare / reverse proxy geo-header
    let cf_city = request.header("cf-ipcity").map(str::trim).unwrap_or("");
    let cf_region = request.header("cf-region").map(str::trim).unwrap_or("");
    let cf_country = request.header("cf-ipcountry").map(str::trim).unwrap_or("");
    if !cf_city.is_empty() || !cf_country.is_empty() {
        let parts: Vec<&str> = [cf_city, cf_region, cf_country]
            .into_iter()
            .filter(|p| !p.is_empty())
            .collect();
        if !parts.is_empty() {
            return parts.join(", ");
        }
    }

    // Klasifikasi akurat untuk jaringan lokal / intranet Pemkab
    if ip == "127.0.0.1" || ip == "::1" || ip.starts_with("127.") {
        return "Localhost / Server Lokal (Pringsewu)".to_owned();
    }
    if ip.starts_with("10.")
        || ip.starts_with("192.168.")
        || ip.starts_with("172.16.")
        || ip.starts_with("172.17.")
        || ip.starts_with("172.18.")
        || ip.starts_with("172.19.")
        || ip.starts_with("172.2")
        || ip.starts_with("172.30.")
        || ip.starts_with("172.31.")
    {
        return "Jaringan Intranet / LAN Lokal".to_owned();
    }

    format!("IP Publik ({ip})")
}

fn detect_device_type(ua: &str) -> String {
    let low = ua.to_ascii_lowercase();
    if low.contains("ipad") || low.contains("tablet") {
        "Tablet".to_owned()
    } else if low.contains("mobile") || low.contains("android") || low.contains("iphone") {
        "Mobile".to_owned()
    } else if low.contains("bot") || low.contains("crawler") || low.contains("spider") {
        "Bot / Crawler".to_owned()
    } else {
        "Desktop".to_owned()
    }
}

async fn extract_query(request: &Request) -> String {
    let params = request.query::<SearchQueryParams>().await.ok();
    let raw = params
        .and_then(|p| {
            p.q.filter(|s| !s.trim().is_empty())
                .or_else(|| p.search.filter(|s| !s.trim().is_empty()))
        })
        .unwrap_or_default();

    // Active WAF Check pada input pencarian publik
    if let Some(attack) = security::detect_malicious_payload(&raw) {
        security::record_blocked_attack(request, "pencarian_portal", attack, &raw).await;
        return String::new();
    }

    security::strict_sanitize_plain(&raw, 100)
}

async fn run_global_search(query: &str) -> laravel::Result<Vec<SearchResultItem>> {
    let q_lower = query.to_lowercase();
    let terms: Vec<&str> = q_lower.split_whitespace().filter(|t| !t.is_empty()).collect();
    if terms.is_empty() {
        return Ok(Vec::new());
    }

    let mut results: Vec<SearchResultItem> = Vec::new();

    // 1. Halaman & Layanan Portal Resmi (Static & Core Features Index)
    for (title, keywords, snippet, url, cat_label) in portal_pages_index() {
        let score = score_match(&q_lower, &terms, title, keywords, snippet);
        if score > 0 {
            results.push(SearchResultItem {
                category: (*cat_label).to_owned(),
                category_key: "halaman".to_owned(),
                title: (*title).to_owned(),
                snippet: (*snippet).to_owned(),
                url: (*url).to_owned(),
                meta: (*url).to_owned(),
                score: score + 6,
            });
        }
    }

    // 2. Dokumen Daerah & Laporan Indeks (Perencanaan, Kajian, Analisis, IID, IDSD, IPKD, LAKIP)
    if let Ok(docs) = RegionalDocument::query()
        .filter(RegionalDocument::deleted_at.is_null() & RegionalDocument::is_published.eq(true))
        .order_by(RegionalDocument::year.desc())
        .get()
        .await
    {
        for doc in docs {
            let meta_search = format!("{} {} {}", doc.doc_type, doc.year, doc.document_number);
            let score = score_match(&q_lower, &terms, &doc.title, &meta_search, &doc.description);
            if score > 0 {
                let (url, cat_label, cat_key) = match doc.category_slug.as_str() {
                    "kajian" => ("/dokumen/kajian".to_owned(), "Dokumen Kajian", "dokumen"),
                    "analisis" => ("/dokumen/analisis".to_owned(), "Dokumen Analisis", "dokumen"),
                    "laporan-iid" => ("/laporan/iid".to_owned(), "Laporan IID", "dokumen"),
                    "laporan-idsd" => ("/laporan/idsd".to_owned(), "Laporan IDSD", "dokumen"),
                    "laporan-ipkd" => ("/laporan/ipkd".to_owned(), "Laporan IPKD", "dokumen"),
                    "laporan-lakip" => ("/laporan/lakip".to_owned(), "Laporan LAKIP", "dokumen"),
                    _ => (
                        format!("/dokumen/perencanaan?jenis={}", doc.doc_type),
                        "Dokumen Perencanaan",
                        "dokumen",
                    ),
                };
                results.push(SearchResultItem {
                    category: cat_label.to_owned(),
                    category_key: cat_key.to_owned(),
                    title: doc.title,
                    snippet: trim_snippet(&doc.description, 165),
                    url,
                    meta: format!("{} • Tahun {} • {}", doc.doc_type, doc.year, doc.document_number),
                    score: score + 4,
                });
            }
        }
    }

    // 3. Berita & Publikasi 6 Bidang
    if let Ok(articles) = NewsArticle::query()
        .filter(NewsArticle::deleted_at.is_null() & NewsArticle::is_published.eq(true))
        .order_by(NewsArticle::created_at.desc())
        .get()
        .await
    {
        for art in articles {
            let plain_content = strip_html_tags(&art.content);
            let score = score_match(&q_lower, &terms, &art.title, &art.excerpt, &plain_content);
            if score > 0 {
                let snippet_src = if !art.excerpt.trim().is_empty() {
                    art.excerpt
                } else {
                    plain_content
                };
                results.push(SearchResultItem {
                    category: "Berita & Warta".to_owned(),
                    category_key: "berita".to_owned(),
                    title: art.title,
                    snippet: trim_snippet(&snippet_src, 165),
                    url: format!("/berita/{}", art.slug),
                    meta: format!("Dilihat {} kali", art.views_count),
                    score: score + 3,
                });
            }
        }
    }

    // 4. Agenda Kegiatan
    if let Ok(agendas) = Agenda::query()
        .filter(Agenda::deleted_at.is_null() & Agenda::is_published.eq(true))
        .order_by(Agenda::start_at.desc())
        .get()
        .await
    {
        for ag in agendas {
            let extra = format!("{} {} {}", ag.category, ag.organizer, ag.location);
            let score = score_match(&q_lower, &terms, &ag.title, &extra, &ag.summary);
            if score > 0 {
                results.push(SearchResultItem {
                    category: "Agenda Kegiatan".to_owned(),
                    category_key: "agenda".to_owned(),
                    title: ag.title,
                    snippet: trim_snippet(&ag.summary, 165),
                    url: format!("/agenda/{}", ag.slug),
                    meta: format!("{} • {}", ag.category, ag.location),
                    score: score + 2,
                });
            }
        }
    }

    // 5. Penghargaan & Prestasi Daerah
    if let Ok(awards) = Award::query()
        .filter(Award::deleted_at.is_null() & Award::is_published.eq(true))
        .order_by(Award::year.desc())
        .get()
        .await
    {
        for aw in awards {
            let extra = format!("{} {} {}", aw.year, aw.category, aw.organizer);
            let score = score_match(&q_lower, &terms, &aw.name, &extra, &aw.description);
            if score > 0 {
                results.push(SearchResultItem {
                    category: "Penghargaan".to_owned(),
                    category_key: "halaman".to_owned(),
                    title: aw.name,
                    snippet: trim_snippet(&aw.description, 165),
                    url: format!("/penghargaan?item={}", aw.id),
                    meta: format!("Tahun {} • {}", aw.year, aw.organizer),
                    score,
                });
            }
        }
    }

    // 6. Potensi Daerah
    if let Ok(potentials) = RegionalPotential::query()
        .filter(RegionalPotential::deleted_at.is_null() & RegionalPotential::is_active.eq(true))
        .get()
        .await
    {
        for pot in potentials {
            let extra = format!("{} {}", pot.sector, pot.district_name);
            let score = score_match(&q_lower, &terms, &pot.title, &extra, &pot.summary);
            if score > 0 {
                results.push(SearchResultItem {
                    category: "Potensi Daerah".to_owned(),
                    category_key: "riset".to_owned(),
                    title: pot.title,
                    snippet: trim_snippet(&pot.summary, 165),
                    url: format!("/potensi-daerah?sektor={}&item={}", pot.sector, pot.id),
                    meta: format!("{} • {}", pot.sector, pot.district_name),
                    score,
                });
            }
        }
    }

    // 7. Prioritas Daerah
    if let Ok(priorities) = RegionalPriority::query()
        .filter(RegionalPriority::deleted_at.is_null() & RegionalPriority::is_active.eq(true))
        .get()
        .await
    {
        for pr in priorities {
            let extra = format!("{} {}", pr.code, pr.period_label);
            let score = score_match(&q_lower, &terms, &pr.title, &extra, &pr.summary);
            if score > 0 {
                results.push(SearchResultItem {
                    category: "Prioritas Daerah".to_owned(),
                    category_key: "riset".to_owned(),
                    title: pr.title,
                    snippet: trim_snippet(&pr.summary, 165),
                    url: format!("/prioritas-daerah?item={}", pr.id),
                    meta: format!("{} • {}", pr.code, pr.period_label),
                    score,
                });
            }
        }
    }

    // 8. Prioritas Nasional
    if let Ok(nat_priorities) = NationalPriority::query()
        .filter(NationalPriority::deleted_at.is_null() & NationalPriority::is_active.eq(true))
        .get()
        .await
    {
        for np in nat_priorities {
            let extra = format!("{} {}", np.code, np.period_label);
            let score = score_match(&q_lower, &terms, &np.title, &extra, &np.description);
            if score > 0 {
                results.push(SearchResultItem {
                    category: "Prioritas Nasional".to_owned(),
                    category_key: "riset".to_owned(),
                    title: np.title,
                    snippet: trim_snippet(&np.description, 165),
                    url: format!("/prioritas-nasional?item={}", np.id),
                    meta: format!("{} • Realisasi {}%", np.code, np.realization_percent),
                    score,
                });
            }
        }
    }

    // 9. Riset & Inovasi Daerah (RIDA)
    if let Ok(research) = ResearchItem::query()
        .filter(ResearchItem::deleted_at.is_null() & ResearchItem::is_active.eq(true))
        .order_by(ResearchItem::year.desc())
        .get()
        .await
    {
        for item in research {
            let extra = format!("{} {} {}", item.category, item.author_or_opd, item.year);
            let score = score_match(&q_lower, &terms, &item.title, &extra, &item.summary);
            if score > 0 {
                let (tab_key, cat_badge) = match item.item_type.as_str() {
                    "hasil_penelitian" => ("penelitian", "Hasil Penelitian"),
                    "layanan_inovasi" => ("layanan", "Layanan Inovasi"),
                    "hibah_kompetisi" => ("kompetisi", "Hibah & Kompetisi"),
                    "laporan_riset" => ("laporan", "Laporan Riset"),
                    _ => ("ringkasan", "Riset & Inovasi"),
                };
                results.push(SearchResultItem {
                    category: cat_badge.to_owned(),
                    category_key: "riset".to_owned(),
                    title: item.title,
                    snippet: trim_snippet(&item.summary, 165),
                    url: format!("/riset-dan-inovasi?tab={tab_key}&item={}", item.id),
                    meta: format!("{} • Tahun {}", item.author_or_opd, item.year),
                    score: score + 2,
                });
            }
        }
    }

    // 10. SWARA BAPPERIDA (Podcast)
    if let Ok(podcasts) = Podcast::query()
        .filter(Podcast::deleted_at.is_null() & Podcast::is_active.eq(true))
        .order_by(Podcast::episode_number.desc())
        .get()
        .await
    {
        for pod in podcasts {
            let extra = format!("podcast swara {} {}", pod.category, pod.host_or_guest);
            let score = score_match(&q_lower, &terms, &pod.title, &extra, &pod.description);
            if score > 0 {
                let tab_media = if pod.media_type == "video" { "video" } else { "audio" };
                results.push(SearchResultItem {
                    category: "SWARA Podcast".to_owned(),
                    category_key: "berita".to_owned(),
                    title: pod.title,
                    snippet: trim_snippet(&pod.description, 165),
                    url: format!("/swara-bapperida?tab={tab_media}&episode={}", pod.id),
                    meta: format!("Ep. {} • {}", pod.episode_number, pod.duration_label),
                    score,
                });
            }
        }
    }

    // 11. Profil Pejabat Struktural
    if let Ok(nodes) = OrganizationNode::query()
        .filter(OrganizationNode::deleted_at.is_null())
        .get()
        .await
    {
        for node in nodes {
            if node.official_name.trim().is_empty() {
                continue;
            }
            let extra = format!("pejabat {} {} {}", node.position_title, node.full_unit_name, node.nip);
            let scope = node.scope_summary.as_deref().unwrap_or("");
            let score = score_match(&q_lower, &terms, &node.official_name, &extra, scope);
            if score > 0 {
                results.push(SearchResultItem {
                    category: "Profil Pejabat".to_owned(),
                    category_key: "halaman".to_owned(),
                    title: format!("{} — {}", node.official_name, node.position_title),
                    snippet: trim_snippet(
                        if scope.is_empty() { &node.full_unit_name } else { scope },
                        165,
                    ),
                    url: format!("/profil/pejabat?pejabat={}", node.id),
                    meta: node.full_unit_name,
                    score,
                });
            }
        }
    }

    results.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| a.title.cmp(&b.title)));
    Ok(results)
}

fn score_match(q_lower: &str, terms: &[&str], title: &str, extra: &str, body: &str) -> i32 {
    let t_low = title.to_lowercase();
    let e_low = extra.to_lowercase();
    let b_low = body.to_lowercase();

    let mut score = 0;

    if t_low == q_lower {
        score += 100;
    } else if t_low.starts_with(q_lower) {
        score += 65;
    } else if t_low.contains(q_lower) {
        score += 45;
    }

    if e_low.contains(q_lower) {
        score += 25;
    }
    if b_low.contains(q_lower) {
        score += 15;
    }

    let mut matched_terms = 0;
    for term in terms {
        let mut hit = false;
        if t_low.contains(term) {
            score += 14;
            hit = true;
        }
        if e_low.contains(term) {
            score += 8;
            hit = true;
        }
        if b_low.contains(term) {
            score += 4;
            hit = true;
        }
        if hit {
            matched_terms += 1;
        }
    }

    // Jika multi-kata, pastikan minimal separuh kata cocok agar hasil tetap relevan
    if terms.len() > 1 && matched_terms == 0 {
        return 0;
    }
    if terms.len() > 1 && matched_terms == terms.len() {
        score += 20;
    }

    score
}

fn strip_html_tags(input: &str) -> String {
    let mut out = String::with_capacity(input.len().min(600));
    let mut in_tag = false;
    for ch in input.chars() {
        if out.len() >= 500 {
            break;
        }
        match ch {
            '<' => in_tag = true,
            '>' => {
                in_tag = false;
                out.push(' ');
            }
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn trim_snippet(text: &str, max_chars: usize) -> String {
    let clean: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if clean.chars().count() <= max_chars {
        clean
    } else {
        let cut: String = clean.chars().take(max_chars).collect();
        format!("{cut}...")
    }
}

fn portal_pages_index() -> &'static [(&'static str, &'static str, &'static str, &'static str, &'static str)] {
    &[
        ("Profil BAPPERIDA Kabupaten Pringsewu", "profil lembaga sejarah dasar hukum perda perbup", "Gambaran umum, sejarah pembentukan, dasar hukum, serta ruang lingkup tugas BAPPERIDA Kabupaten Pringsewu.", "/profil/bapperida", "Halaman Profil"),
        ("Visi dan Misi BAPPERIDA Pringsewu", "visi misi tujuan sasaran rpjm", "Arah haluan visi dan misi pembangunan daerah Kabupaten Pringsewu.", "/profil/visi-misi", "Halaman Profil"),
        ("Struktur Organisasi (SOTK)", "struktur organisasi bagan sotk kaban sekretaris kabid", "Bagan tata kelola struktur organisasi BAPPERIDA Kabupaten Pringsewu sesuai Perbup No. 38 Tahun 2025.", "/profil/struktur-organisasi", "Halaman Profil"),
        ("Tugas Pokok dan Fungsi (Tupoksi)", "tupoksi tugas fungsi wewenang", "Uraian lengkap tugas pokok dan fungsi BAPPERIDA Kabupaten Pringsewu.", "/profil/tupoksi", "Halaman Profil"),
        ("Profil Pejabat Struktural", "pejabat kepala badan sekretaris kabid kasubbag", "Daftar profil pejabat struktural dan pimpinan bidang di lingkungan BAPPERIDA Pringsewu.", "/profil/pejabat", "Halaman Profil"),
        ("Statistik Pegawai ASN", "statistik pegawai asn pns pppk pendidikan golongan", "Data demografi, kualifikasi pendidikan, golongan, dan daftar nominatif aparatur BAPPERIDA.", "/profil/statistik-pegawai", "Halaman Profil"),
        ("Kontak Kami & Peta Lokasi Kantor", "kontak alamat telepon email instagram youtube peta maps", "Alamat kantor pusat, jam pelayanan, nomor telepon, email resmi, media sosial, dan peta lokasi.", "/profil/kontak", "Halaman Profil"),
        ("Dokumen Perencanaan Daerah (RPJPD, RPJMD, RKPD, Renstra, Renja)", "dokumen perencanaan rkpd rpjmd rpjpd renstra renja unduh", "Akses, baca langsung, dan unduh dokumen induk perencanaan pembangunan Kabupaten Pringsewu.", "/dokumen/perencanaan", "Dokumen Daerah"),
        ("Dokumen Kajian Pembangunan", "dokumen kajian naskah akademik riset kebijakan kelayakan", "Publikasi dokumen kajian strategis, naskah akademik, dan penelitian kebijakan daerah.", "/dokumen/kajian", "Dokumen Daerah"),
        ("Dokumen Analisis Ekonomi & Pembangunan", "dokumen analisis ekonomi makro statistik spasial", "Publikasi dokumen analisis makroekonomi, statistik pembangunan, dan evaluasi wilayah.", "/dokumen/analisis", "Dokumen Daerah"),
        ("Indeks Inovasi Daerah (IID)", "laporan indeks inovasi daerah iid iga kemendagri", "Laporan pengukuran Indeks Inovasi Daerah (IID) Kabupaten Pringsewu.", "/laporan/iid", "Laporan Indeks"),
        ("Indeks Daya Saing Daerah (IDSD)", "laporan indeks daya saing daerah idsd brin", "Dokumen hasil pengukuran pilar Indeks Daya Saing Daerah (IDSD) Kabupaten Pringsewu.", "/laporan/idsd", "Laporan Indeks"),
        ("Indeks Pengelolaan Keuangan Daerah (IPKD)", "laporan indeks pengelolaan keuangan daerah ipkd apbd", "Laporan pengukuran kualitas tata kelola dan transparansi keuangan daerah (IPKD).", "/laporan/ipkd", "Laporan Indeks"),
        ("LAKIP (Laporan Akuntabilitas Kinerja Instansi Pemerintah)", "laporan lakip sakip akuntabilitas kinerja 2018 2025", "Arsip lengkap dokumen LAKIP BAPPERIDA Kabupaten Pringsewu lintas tahun anggaran.", "/laporan/lakip", "Laporan Indeks"),
        ("Penghargaan & Prestasi Daerah", "penghargaan prestasi award iga ppd", "Galeri penghargaan dan apresiasi pembangunan serta inovasi Kabupaten Pringsewu.", "/penghargaan", "Halaman Portal"),
        ("Capaian Pembangunan Kabupaten Pringsewu", "capaian pembangunan ipm pertumbuhan ekonomi grafik indikator makro", "Dashboard grafik tren dan data indikator makro capaian pembangunan Kabupaten Pringsewu.", "/capaian-pembangunan", "Data & Grafik"),
        ("WebGIS Sistem Informasi Geografis Pringsewu", "gis webgis peta spasial koordinat kecamatan satelit", "Peta interaktif persebaran lokasi strategis, infrastruktur, dan data kewilayahan 9 kecamatan.", "/gis", "WebGIS Spasial"),
        ("Prioritas Daerah Kabupaten Pringsewu", "prioritas daerah program unggulan strategi rpjmd", "Daftar program prioritas daerah dan strategi percepatan pembangunan Kabupaten Pringsewu.", "/prioritas-daerah", "Program Daerah"),
        ("Prioritas Nasional (PPN) di Pringsewu", "prioritas nasional ppn sinkronisasi pusat", "Sinkronisasi 9 Program Prioritas Nasional dan peta capaian di Kabupaten Pringsewu.", "/prioritas-nasional", "Program Daerah"),
        ("Potensi Daerah & Peluang Investasi", "potensi daerah investasi pariwisata pertanian perikanan umkm", "Profil potensi unggulan daerah, WebGIS persebaran potensi, serta galeri foto dan video.", "/potensi-daerah", "Potensi Daerah"),
        ("SDGs Daerah (17 Tujuan Pembangunan Berkelanjutan)", "sdgs tpb tujuan pembangunan berkelanjutan rad kemitraan", "Dashboard capaian 17 Tujuan Pembangunan Berkelanjutan (SDGs) dan kemitraan daerah.", "/sdgs-daerah", "Program Daerah"),
        ("Percepatan Penurunan Stunting (TPPS)", "stunting prevalensi balita tpps konvergensi kecamatan", "Data prevalensi stunting, 8 aksi konvergensi, grafik tren, dan peta sebaran 9 kecamatan.", "/stunting", "Program Daerah"),
        ("Standar Pelayanan Minimal (SPM)", "spm standar pelayanan minimal 6 bidang wajib dasar", "Capaian Standar Pelayanan Minimal 6 bidang urusan wajib pelayanan dasar daerah.", "/spm", "Program Daerah"),
        ("Penanggulangan Kemiskinan (TKPKD)", "kemiskinan tkpkd bps p0 p1 p2 bantuan sosial", "Dashboard tren kemiskinan, indikator BPS, program penanggulangan, dan peta sebaran.", "/kemiskinan", "Program Daerah"),
        ("Riset dan Inovasi Daerah (RIDA)", "riset inovasi rida penelitian kompetisi hibah jurnal", "Hasil penelitian PDF, layanan inovasi, kompetisi daerah, dan pengajuan inovasi masyarakat.", "/riset-dan-inovasi", "Riset & Inovasi"),
        ("Survei Kepuasan Masyarakat (IKM)", "ikm survei kepuasan masyarakat permenpan nilai mutu", "Formulir dan hasil transparan Survei Indeks Kepuasan Masyarakat BAPPERIDA Pringsewu.", "/ikm", "Layanan Publik"),
        ("SWARA BAPPERIDA (Audio & Video Podcast)", "swara bapperida podcast audio video youtube bincang", "Pemutar podcast audio dan video resmi BAPPERIDA Kabupaten Pringsewu.", "/swara-bapperida", "Media & Podcast"),
        ("E-Musrenbang RKPD Berjenjang", "e-musrenbang musrenbang usulan pekon desa kecamatan rkpd", "Portal perencanaan pembangunan berjenjang dari tingkat Pekon/Kelurahan hingga Kecamatan.", "/e-musrenbang", "Layanan Publik"),
        ("Layanan Pengaduan SPAN-LAPOR! & IKM", "layanan pengaduan aspirasi span lapor ikm", "Kanal resmi pengaduan masyarakat SP4N-LAPOR! dan Survei Kepuasan Masyarakat (IKM).", "/layanan", "Layanan Publik"),
        ("Pengajuan Data & Permohonan Informasi Publik (PPID)", "pengajuan data ppid permohonan informasi publik alur", "Portal akses cepat E-Musrenbang dan Permohonan Informasi Publik PPID Kabupaten Pringsewu.", "/pengajuan-data", "Layanan Publik"),
        ("Agenda Kegiatan BAPPERIDA", "agenda jadwal kegiatan musrenbang rapat forum timeline", "Timeline lengkap jadwal dan dokumentasi agenda kegiatan BAPPERIDA Kabupaten Pringsewu.", "/agenda", "Agenda Kegiatan"),
        ("Warta & Berita 6 Bidang", "berita warta publikasi ppe ppm psda ipw rida umum", "Kumpulan berita resmi dan publikasi pembangunan dari 6 bidang kerja BAPPERIDA.", "/berita", "Berita & Warta"),
    ]
}
