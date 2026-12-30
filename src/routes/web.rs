use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::middleware::require_super_admin;
use crate::http::handlers::{
    admin_account, admin_achievements, admin_agendas, admin_audit_trail, admin_auth, admin_awards, admin_comments, admin_dashboard,
    admin_data_popup, admin_documents, admin_footer, admin_gis, admin_header_theme, admin_hero_slides, admin_home_stats,
    admin_ikm, admin_layanan, admin_loader, admin_musrenbang,
    admin_national_priorities, admin_news, admin_podcasts, admin_potentials, admin_poverty,
    admin_priorities, admin_profile, admin_research, admin_running_texts, admin_sdgs,
    admin_search_audit, admin_seo, admin_shortcuts, admin_spm, admin_stunting, admin_tickets, admin_topbar, admin_users,
    portal,
    public_achievements, public_agendas, public_awards, public_documents, public_gis, public_ikm,
    public_musrenbang, public_national_priorities, public_news, public_podcasts,
    public_potentials, public_poverty, public_priorities, public_profile, public_research,
    public_sdgs, public_search, public_spm, public_stunting, sppg_audit,
};

pub fn routes(route: &mut Router) {
    route.get("/", portal::home);
    route.get("/sitemap.xml", admin_seo::sitemap_xml);
    route.get("/robots.txt", admin_seo::robots_txt);

    // Pencarian Global & Live Search API (Google-style)
    route.get("/pencarian", public_search::index);
    route
        .get("/api/pencarian", public_search::suggest)
        .middleware(Throttle::per_minute(60).bucket("public-live-search"));

    // Profil Kelembagaan BAPPERIDA Kabupaten Pringsewu
    route.get("/profil/bapperida", public_profile::bapperida);
    route.get("/profil/visi-misi", public_profile::visi_misi);
    route.get(
        "/profil/struktur-organisasi",
        public_profile::struktur_organisasi,
    );
    route.get("/profil/tupoksi", public_profile::tupoksi);
    route.get("/profil/pejabat", public_profile::pejabat);
    route.get(
        "/profil/statistik-pegawai",
        public_profile::statistik_pegawai,
    );
    route.get("/profil/kontak", public_profile::kontak);

    // Dokumen Daerah (Perencanaan, Kajian, Analisis)
    route.get("/dokumen", async || redirect!(public_documents::perencanaan));
    route.get("/dokumen/perencanaan", public_documents::perencanaan);
    route.get("/dokumen/kajian", public_documents::kajian);
    route.get("/dokumen/analisis", public_documents::analisis);

    // Laporan & Indeks Resmi
    route.get("/laporan/iid", public_documents::laporan_iid);
    route.get("/laporan/idsd", public_documents::laporan_idsd);
    route.get("/laporan/ipkd", public_documents::laporan_ipkd);
    route.get("/laporan/lakip", public_documents::laporan_lakip);

    // Penghargaan & Prestasi Daerah
    route.get("/penghargaan", public_awards::index);
    route.post(
        "/dokumen/{regional_document}/unduh",
        public_documents::track_download,
    );

    // Berita Publik, Daftar per Bidang & Komentar Ber-CAPTCHA
    route.get("/berita", public_news::index);
    route.get("/berita/bidang/{slug}", public_news::category);
    route
        .post("/berita/captcha/refresh", public_news::refresh_comment_captcha)
        .middleware(Throttle::per_minute(20).bucket("comment-captcha"));
    route.get("/berita/{slug}", public_news::show);
    route
        .post("/berita/{slug}/komentar", public_news::store_comment)
        .middleware(Throttle::per_minute(5).bucket("public-comment-submit"));

    // Agenda Kegiatan Publik (Timeline & Detail)
    route.get("/agenda", public_agendas::index);
    route.get("/agenda/{slug}", public_agendas::show);

    // Capaian Pembangunan Daerah (Grafik & Indikator Makro-Sektoral)
    route.get("/capaian-pembangunan", public_achievements::index);

    // Sistem Informasi Geografis (WebGIS Interaktif Kabupaten Pringsewu)
    route.get("/gis", public_gis::index);

    // Prioritas Daerah (Program Unggulan & Strategi RPJMD)
    route.get("/prioritas-daerah", public_priorities::index);

    // Prioritas Nasional (9 PPN & Peta Spasial Capaian Kabupaten Pringsewu)
    route.get("/prioritas-nasional", public_national_priorities::index);

    // Potensi Daerah & Peluang Investasi (4 Widget Berwarna, WebGIS, Galeri Foto & Video)
    route.get("/potensi-daerah", public_potentials::index);

    // SDGs Daerah (17 Tujuan Pembangunan Berkelanjutan / RAD TPB Kabupaten Pringsewu)
    route.get("/sdgs-daerah", public_sdgs::index);

    // Percepatan Penurunan Stunting (TPPS, 8 Aksi Konvergensi, Grafik Tren & Peta Sebaran)
    route.get("/stunting", public_stunting::index);

    // Standar Pelayanan Minimal (SPM 6 Bidang Urusan Wajib Pelayanan Dasar)
    route.get("/spm", public_spm::index);

    // Penanggulangan Kemiskinan (TKPKD, Tren BPS P0/P1/P2 & Peta Sebaran 9 Kecamatan)
    route.get("/kemiskinan", public_poverty::index);

    // Riset & Inovasi Daerah (RIDA — Hasil Penelitian PDF, Layanan, Kompetisi & Pengajuan Publik)
    route.get("/riset-dan-inovasi", public_research::index);
    route
        .post("/riset-dan-inovasi/ajukan", public_research::submit_innovation)
        .middleware(Throttle::per_minute(5).bucket("public-innovation-submit"));

    // Layanan & Aspirasi Publik (SPAN-LAPOR! & IKM), Pengajuan Data & Audit SPPG (MBG)
    route.get("/layanan", public_ikm::layanan);
    route.get("/pengajuan-data", public_ikm::pengajuan_data);
    route.get("/audit-sppg", sppg_audit::public_index);
    route.get("/audit-sppg/{sppg_audit}/pdf", sppg_audit::pdf_report);

    // Survei Kepuasan Masyarakat (IKM — 9 Unsur PermenPAN-RB No. 14/2017)
    route.get("/ikm", public_ikm::index);
    route
        .post("/ikm", public_ikm::store)
        .middleware(Throttle::per_minute(5).bucket("public-ikm-submit"));

    // SWARA BAPPERIDA (Audio Podcast Spotify-Style & Video Podcast)
    route.get("/swara-bapperida", public_podcasts::index);

    // API Resmi Wilayah 9 Kecamatan & 131 Pekon/Kelurahan Kabupaten Pringsewu
    route.get("/api/wilayah/pringsewu/pekon", public_musrenbang::villages_api);

    // E-Musrenbang Publik (Ringkasan, Siklus & Pelacakan Tiket; Pengajuan via Login Admin)
    route.get("/e-musrenbang", public_musrenbang::index);

    // Otentikasi Terpadu Standar Internasional (/auth/signin, /auth/signout, /auth/captcha/refresh)
    // Rute lama /admin/login sengaja dinonaktifkan (404) untuk menangkal scanner & bot brute-force.
    route.prefix("/auth").group(|route| {
        route
            .middleware(RedirectIfAuthenticated)
            .group(|route| {
                route.get("/signin", admin_auth::show_login);
                route
                    .post("/signin", admin_auth::login)
                    .middleware(Throttle::per_minute(15).bucket("admin-login-ip"));
                route
                    .post("/captcha/refresh", admin_auth::refresh_captcha)
                    .middleware(Throttle::per_minute(15).bucket("admin-captcha"));
            });

        route.middleware(Authenticate).group(|route| {
            route.post("/signout", admin_auth::logout);
        });
    });

    route.prefix("/admin").group(|route| {
        route.middleware(Authenticate).group(|route| {
            // Rute yang dapat diakses seluruh peran terautentikasi (Super Admin, Admin Kecamatan, Admin Pekon, Pengelola SPPG)
            route.get("/", async || redirect!(admin_dashboard::index));
            route.get("/dashboard", admin_dashboard::index);

            // E-Musrenbang (Pengajuan Berjenjang Pekon/Kecamatan & Verifikasi — di-scope ketat oleh RBAC di handler)
            route.get("/e-musrenbang", admin_musrenbang::index);
            route.post("/e-musrenbang/ajukan", admin_musrenbang::store_proposal);
            route.put(
                "/e-musrenbang/{musrenbang_proposal}/verifikasi",
                admin_musrenbang::verify,
            );
            route.delete(
                "/e-musrenbang/{musrenbang_proposal}",
                admin_musrenbang::destroy,
            );

            // Audit Kelayakan SPPG (MBG) — Multi-Tier: Pengelola SPPG, Operator Kecamatan & Super Admin
            route.get("/audit-sppg", sppg_audit::admin_index);
            route.post("/audit-sppg/settings", sppg_audit::update_settings);
            route
                .post("/audit-sppg/upload-evidence", sppg_audit::upload_evidence)
                .middleware(Throttle::per_minute(30).bucket("sppg-evidence-upload"));
            route
                .post("/audit-sppg", sppg_audit::store)
                .middleware(Throttle::per_minute(12).bucket("sppg-audit-mutate"));
            route
                .post("/audit-sppg/{sppg_audit}", sppg_audit::update_item)
                .middleware(Throttle::per_minute(12).bucket("sppg-audit-mutate"));
            route
                .post(
                    "/audit-sppg/{sppg_audit}/verify-kecamatan",
                    sppg_audit::verify_kecamatan,
                )
                .middleware(Throttle::per_minute(20).bucket("sppg-audit-verify"));
            route
                .post(
                    "/audit-sppg/{sppg_audit}/verify-kabupaten",
                    sppg_audit::verify_kabupaten,
                )
                .middleware(Throttle::per_minute(20).bucket("sppg-audit-verify"));
            route.delete("/audit-sppg/{sppg_audit}", sppg_audit::destroy);

            // Manajemen Pengguna (Super Admin: semua; Admin Kecamatan: Pekon & SPPG di kecamatannya)
            route.get("/pengguna", admin_users::index);
            route.get("/pengguna/export-excel", admin_users::export_excel);
            route.post("/pengguna/generate-massal", admin_users::bulk_generate);
            route.post("/pengguna", admin_users::store);
            route.put("/pengguna/{user}", admin_users::update_item);
            route.patch("/pengguna/{user}/toggle", admin_users::toggle);
            route.post("/pengguna/{user}/reset-password", admin_users::reset_password);
            route.delete("/pengguna/{user}", admin_users::destroy);

            // Direktori Identitas Operator & Kontak WA (Super Admin: 3 role; Admin Kecamatan: Admin Pekon wilayahnya)
            route.get("/identitas-operator", admin_users::operator_directory);
            route.get(
                "/identitas-operator/export-excel",
                admin_users::export_operator_identities_excel,
            );

            // Profil & Pengaturan Akun (Semua Role)
            route.get("/profil", admin_account::show_profile);
            route.post("/profil", admin_account::update_profile);
            route.post("/profil/media", admin_account::update_media);
            route.get("/pengaturan-akun", admin_account::show_settings);
            route
                .post("/pengaturan-akun/password", admin_account::update_password)
                .middleware(Throttle::per_minute(10).bucket("account-password-change"));

            // Ticket Komunikasi Antar Role (Semua Role)
            route.get("/ticket", admin_tickets::index);
            route
                .post("/ticket", admin_tickets::store)
                .middleware(Throttle::per_minute(15).bucket("ticket-create"));
            route
                .post("/ticket/{support_ticket}/reply", admin_tickets::reply)
                .middleware(Throttle::per_minute(30).bucket("ticket-reply"));
            route.post("/ticket/{support_ticket}/status", admin_tickets::update_status);

            // =========================================================================
            // DEFENSE-IN-DEPTH RBAC: KHUSUS SUPER ADMIN BAPPERIDA (HTTP 403 FORBIDDEN
            // + AUDIT LOG JIKA ADMIN PEKON / KECAMATAN MENCOBA BYPASS URL LANGSUNG)
            // =========================================================================
            route.middleware(require_super_admin).group(|route| {
                route.put("/e-musrenbang/jadwal", admin_musrenbang::update_schedule);

                // Pengelolaan Beranda
                route.get("/beranda/topbar", admin_topbar::edit);
                route.put("/beranda/topbar", admin_topbar::update);
                route.get("/beranda/header", admin_header_theme::edit);
                route.post("/beranda/header", admin_header_theme::update_settings);

                route.get("/beranda/loader", admin_loader::edit);
                route.post("/beranda/loader", admin_loader::update_settings);

                // Profil & Kelembagaan
                route.get("/profil/bapperida", admin_profile::edit_bapperida);
                route.put("/profil/bapperida", admin_profile::update_bapperida);
                route.get("/profil/visi-misi", admin_profile::edit_visi_misi);
                route.put("/profil/visi-misi", admin_profile::update_visi_misi);
                route.get("/profil/struktur-organisasi", admin_profile::index_struktur);
                route.post("/profil/struktur-organisasi", admin_profile::store_org_node);
                route.put(
                    "/profil/struktur-organisasi/{organization_node}",
                    admin_profile::update_org_node,
                );
                route.patch(
                    "/profil/struktur-organisasi/{organization_node}/toggle",
                    admin_profile::toggle_org_node,
                );
                route.delete(
                    "/profil/struktur-organisasi/{organization_node}",
                    admin_profile::destroy_org_node,
                );
                route.get("/profil/tupoksi", admin_profile::edit_tupoksi);
                route.put("/profil/tupoksi", admin_profile::update_tupoksi);
                route.get("/profil/pejabat", admin_profile::index_pejabat);
                route.post(
                    "/profil/pejabat/{organization_node}",
                    admin_profile::update_pejabat,
                );
                route.get("/profil/statistik-pegawai", admin_profile::index_employees);
                route.post("/profil/statistik-pegawai", admin_profile::store_employee);
                route.put(
                    "/profil/statistik-pegawai/{employee}",
                    admin_profile::update_employee,
                );
                route.patch(
                    "/profil/statistik-pegawai/{employee}/toggle",
                    admin_profile::toggle_employee,
                );
                route.delete(
                    "/profil/statistik-pegawai/{employee}",
                    admin_profile::destroy_employee,
                );
                route.get("/profil/kontak", admin_profile::edit_kontak);
                route.put("/profil/kontak", admin_profile::update_kontak);

            route.get("/beranda/teks-berjalan", admin_running_texts::index);
            route.post("/beranda/teks-berjalan", admin_running_texts::store);
            route.put(
                "/beranda/teks-berjalan/{running_text}",
                admin_running_texts::update_item,
            );
            route.patch(
                "/beranda/teks-berjalan/{running_text}/toggle",
                admin_running_texts::toggle,
            );
            route.delete(
                "/beranda/teks-berjalan/{running_text}",
                admin_running_texts::destroy,
            );

            route.get("/beranda/hero-slider", admin_hero_slides::index);
            route.post("/beranda/hero-slider", admin_hero_slides::store);
            route.post(
                "/beranda/hero-slider/{hero_slide}",
                admin_hero_slides::update_item,
            );
            route.patch(
                "/beranda/hero-slider/{hero_slide}/toggle",
                admin_hero_slides::toggle,
            );
            route.delete(
                "/beranda/hero-slider/{hero_slide}",
                admin_hero_slides::destroy,
            );

            route.get("/beranda/shortcut", admin_shortcuts::index);
            route.post("/beranda/shortcut", admin_shortcuts::store);
            route.post(
                "/beranda/shortcut/{shortcut_menu}",
                admin_shortcuts::update_item,
            );
            route.patch(
                "/beranda/shortcut/{shortcut_menu}/toggle",
                admin_shortcuts::toggle,
            );
            route.delete(
                "/beranda/shortcut/{shortcut_menu}",
                admin_shortcuts::destroy,
            );

            // Footer Website Dinamis & Statistik Grafik Beranda
            route.get("/beranda/footer", admin_footer::edit);
            route.post("/beranda/footer", admin_footer::update_settings);
            route.get("/beranda/statistik", admin_home_stats::edit);
            route.post("/beranda/statistik", admin_home_stats::update_settings);

                // Publikasi & Konten: Dokumen Daerah, Berita 6 Bidang & Moderasi Komentar
                route.get("/dokumen", admin_documents::index);
                route.post("/dokumen", admin_documents::store);
                route.post("/dokumen/{regional_document}", admin_documents::update_item);
                route.patch("/dokumen/{regional_document}/toggle", admin_documents::toggle);
                route.delete("/dokumen/{regional_document}", admin_documents::destroy);

                // Penghargaan & Prestasi Daerah
                route.get("/penghargaan", admin_awards::index);
                route.post("/penghargaan", admin_awards::store);
                route.post("/penghargaan/{award}", admin_awards::update_item);
                route.patch("/penghargaan/{award}/toggle", admin_awards::toggle);
                route.delete("/penghargaan/{award}", admin_awards::destroy);

                route.get("/berita", admin_news::index);
            route.post("/berita", admin_news::store);
            route.post("/berita/upload-media", admin_news::upload_inline_image);
            route.post("/berita/{news_article}", admin_news::update_item);
            route.patch("/berita/{news_article}/toggle", admin_news::toggle);
            route.delete("/berita/{news_article}", admin_news::destroy);

            route.get("/komentar", admin_comments::index);
            route.patch("/komentar/{news_comment}/approve", admin_comments::approve);
            route.patch("/komentar/{news_comment}/reject", admin_comments::reject);
            route.delete("/komentar/{news_comment}", admin_comments::destroy);

            // Agenda Kegiatan
            route.get("/agenda", admin_agendas::index);
            route.post("/agenda", admin_agendas::store);
            route.put("/agenda/{agenda}", admin_agendas::update_item);
            route.patch("/agenda/{agenda}/toggle", admin_agendas::toggle);
            route.delete("/agenda/{agenda}", admin_agendas::destroy);

            // Capaian Pembangunan (Indikator Makro/Sektoral & Grafik Tren)
            route.get("/capaian-pembangunan", admin_achievements::index);
            route.post(
                "/capaian-pembangunan/indikator",
                admin_achievements::store_indicator,
            );
            route.put(
                "/capaian-pembangunan/indikator/{development_achievement}",
                admin_achievements::update_indicator,
            );
            route.patch(
                "/capaian-pembangunan/indikator/{development_achievement}/toggle",
                admin_achievements::toggle_indicator,
            );
            route.delete(
                "/capaian-pembangunan/indikator/{development_achievement}",
                admin_achievements::destroy_indicator,
            );
            route.post("/capaian-pembangunan/tren", admin_achievements::store_trend);
            route.put(
                "/capaian-pembangunan/tren/{achievement_trend}",
                admin_achievements::update_trend,
            );
            route.delete(
                "/capaian-pembangunan/tren/{achievement_trend}",
                admin_achievements::destroy_trend,
            );

            // Sistem Informasi Geografis (GIS 9 Kecamatan & Titik Lokasi)
            route.get("/gis", admin_gis::index);
            route.put("/gis/kecamatan/{gis_district}", admin_gis::update_district);
            route.post("/gis/titik", admin_gis::store_point);
            route.put("/gis/titik/{gis_point}", admin_gis::update_point);
            route.patch("/gis/titik/{gis_point}/toggle", admin_gis::toggle_point);
            route.delete("/gis/titik/{gis_point}", admin_gis::destroy_point);

            // Prioritas Daerah (Program & Strategi RPJMD)
            route.get("/prioritas-daerah", admin_priorities::index);
            route.post("/prioritas-daerah", admin_priorities::store);
            route.post("/prioritas-daerah/{regional_priority}", admin_priorities::update_item);
            route.patch("/prioritas-daerah/{regional_priority}/toggle", admin_priorities::toggle);
            route.delete("/prioritas-daerah/{regional_priority}", admin_priorities::destroy);

            // Prioritas Nasional (9 PPN)
            route.get("/prioritas-nasional", admin_national_priorities::index);
            route.post("/prioritas-nasional", admin_national_priorities::store);
            route.put(
                "/prioritas-nasional/{national_priority}",
                admin_national_priorities::update_item,
            );
            route.patch(
                "/prioritas-nasional/{national_priority}/toggle",
                admin_national_priorities::toggle,
            );
            route.delete(
                "/prioritas-nasional/{national_priority}",
                admin_national_priorities::destroy,
            );

            // Potensi Daerah & Galeri Foto/Video
            route.get("/potensi-daerah", admin_potentials::index);
            route.post("/potensi-daerah", admin_potentials::store_potential);
            route.post(
                "/potensi-daerah/{regional_potential}",
                admin_potentials::update_potential,
            );
            route.patch(
                "/potensi-daerah/{regional_potential}/toggle",
                admin_potentials::toggle_potential,
            );
            route.delete(
                "/potensi-daerah/{regional_potential}",
                admin_potentials::destroy_potential,
            );
            route.post("/potensi-daerah/media", admin_potentials::store_media);
            route.post(
                "/potensi-daerah/media/{potential_media}",
                admin_potentials::update_media,
            );
            route.patch(
                "/potensi-daerah/media/{potential_media}/toggle",
                admin_potentials::toggle_media,
            );
            route.delete(
                "/potensi-daerah/media/{potential_media}",
                admin_potentials::destroy_media,
            );

            // SDGs Daerah (17 Tujuan Pembangunan Berkelanjutan & Kemitraan Multi-Pihak)
            route.get("/sdgs-daerah", admin_sdgs::index);
            route.post("/sdgs-daerah", admin_sdgs::store);
            route.put("/sdgs-daerah/{sdgs_goal}", admin_sdgs::update_item);
            route.patch("/sdgs-daerah/{sdgs_goal}/toggle", admin_sdgs::toggle);
            route.delete("/sdgs-daerah/{sdgs_goal}", admin_sdgs::destroy);
            route.patch(
                "/sdgs-daerah/kolaborasi/toggle",
                admin_sdgs::toggle_collaboration,
            );
            route.post(
                "/sdgs-daerah/kemitraan",
                admin_sdgs::store_partnership,
            );
            route.put(
                "/sdgs-daerah/kemitraan/{sdgs_partnership}",
                admin_sdgs::update_partnership,
            );
            route.patch(
                "/sdgs-daerah/kemitraan/{sdgs_partnership}/toggle",
                admin_sdgs::toggle_partnership,
            );
            route.delete(
                "/sdgs-daerah/kemitraan/{sdgs_partnership}",
                admin_sdgs::destroy_partnership,
            );

            // Percepatan Penurunan Stunting (Tren Prevalensi, 8 Aksi Konvergensi, Intervensi & Lokus)
            route.get("/stunting", admin_stunting::index);
            route.post("/stunting/tren", admin_stunting::store_trend);
            route.put("/stunting/tren/{stunting_trend}", admin_stunting::update_trend);
            route.delete(
                "/stunting/tren/{stunting_trend}",
                admin_stunting::destroy_trend,
            );
            route.post("/stunting/aksi", admin_stunting::store_action);
            route.put("/stunting/aksi/{stunting_action}", admin_stunting::update_action);
            route.patch(
                "/stunting/aksi/{stunting_action}/toggle",
                admin_stunting::toggle_action,
            );
            route.delete(
                "/stunting/aksi/{stunting_action}",
                admin_stunting::destroy_action,
            );

            // Standar Pelayanan Minimal (SPM 6 Bidang & Tren Indeks)
            route.get("/spm", admin_spm::index);
            route.post("/spm/bidang", admin_spm::store_sector);
            route.put("/spm/bidang/{spm_sector}", admin_spm::update_sector);
            route.patch("/spm/bidang/{spm_sector}/toggle", admin_spm::toggle_sector);
            route.delete("/spm/bidang/{spm_sector}", admin_spm::destroy_sector);
            route.post("/spm/tren", admin_spm::store_trend);
            route.put("/spm/tren/{spm_trend}", admin_spm::update_trend);
            route.delete("/spm/tren/{spm_trend}", admin_spm::destroy_trend);
            route.post("/spm/media", admin_spm::store_media);
            route.post("/spm/media/{spm_media}", admin_spm::update_media);
            route.patch("/spm/media/{spm_media}/toggle", admin_spm::toggle_media);
            route.delete("/spm/media/{spm_media}", admin_spm::destroy_media);

            // Penanggulangan Kemiskinan (Tren BPS & Program TKPKD)
            route.get("/kemiskinan", admin_poverty::index);
            route.post("/kemiskinan/tren", admin_poverty::store_trend);
            route.put("/kemiskinan/tren/{poverty_trend}", admin_poverty::update_trend);
            route.delete(
                "/kemiskinan/tren/{poverty_trend}",
                admin_poverty::destroy_trend,
            );
            route.post("/kemiskinan/program", admin_poverty::store_program);
            route.put(
                "/kemiskinan/program/{poverty_program}",
                admin_poverty::update_program,
            );
            route.patch(
                "/kemiskinan/program/{poverty_program}/toggle",
                admin_poverty::toggle_program,
            );
            route.delete(
                "/kemiskinan/program/{poverty_program}",
                admin_poverty::destroy_program,
            );

            // Riset & Inovasi Daerah (RIDA — Konten PDF/Gambar & Pengajuan Inovasi Publik)
            route.get("/riset-dan-inovasi", admin_research::index);
            route.patch(
                "/riset-dan-inovasi/pengajuan/toggle",
                admin_research::toggle_submission_feature,
            );
            route.post("/riset-dan-inovasi/item", admin_research::store_item);
            route.post(
                "/riset-dan-inovasi/item/{research_item}",
                admin_research::update_item,
            );
            route.patch(
                "/riset-dan-inovasi/item/{research_item}/toggle",
                admin_research::toggle_item,
            );
            route.delete(
                "/riset-dan-inovasi/item/{research_item}",
                admin_research::destroy_item,
            );
            route.put(
                "/riset-dan-inovasi/pengajuan/{innovation_submission}",
                admin_research::review_submission,
            );
            route.delete(
                "/riset-dan-inovasi/pengajuan/{innovation_submission}",
                admin_research::destroy_submission,
            );

            // Survei Kepuasan Masyarakat (IKM), Halaman Layanan & Popup Pengajuan Data
            route.get("/ikm", admin_ikm::index);
            route.patch("/ikm/{ikm_response}/toggle", admin_ikm::toggle_verify);
            route.delete("/ikm/{ikm_response}", admin_ikm::destroy);
            route.get("/layanan/halaman", admin_layanan::edit);
            route.post("/layanan/halaman", admin_layanan::update_settings);
            route.post("/layanan/halaman/upload-icon", admin_layanan::upload_icon);
            route.get("/pengajuan-data/popup", admin_data_popup::edit);
            route.post("/pengajuan-data/popup", admin_data_popup::update_settings);

            // SWARA BAPPERIDA (Audio & Video Podcast)
            route.get("/swara-bapperida", admin_podcasts::index);
            route.post("/swara-bapperida", admin_podcasts::store);
            route.post("/swara-bapperida/{podcast}", admin_podcasts::update_item);
            route.patch("/swara-bapperida/{podcast}/toggle", admin_podcasts::toggle);
            route.delete("/swara-bapperida/{podcast}", admin_podcasts::destroy);

            // Analisa & Audit Pencarian (ISO Audit + Export Excel)
            route.get("/audit-pencarian", admin_search_audit::index);
            route.get("/audit-pencarian/export-excel", admin_search_audit::export_excel);
            route.delete("/audit-pencarian/{search_log}", admin_search_audit::destroy);

            // Audit Trail Keamanan ISO (Paginasi + Filter + Export Excel)
            route.get("/audit-trail", admin_audit_trail::index);
            route.get("/audit-trail/export-excel", admin_audit_trail::export_excel);

            // Pengaturan SEO, Open Graph & Sitemap
            route.get("/seo", admin_seo::edit);
            route.post("/seo", admin_seo::update_settings);
            });
        });
    });

    route.fallback(async || laravel::abort(404));
}
