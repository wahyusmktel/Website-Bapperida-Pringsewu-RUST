use laravel::model::{create, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model(table = "regional_priorities")]
pub struct RegionalPriority {
    pub id: Uuid,
    pub kind: String,
    pub code: String,
    pub title: String,
    pub summary: String,
    pub details: String,
    pub image_path: Option<String>,
    #[default]
    pub icon_key: String,
    #[default]
    pub period_label: String,
    pub target_outcome: Option<String>,
    pub lead_opd: Option<String>,
    #[default]
    pub progress_percent: i32,
    #[default]
    pub sort_order: i32,
    #[default]
    pub is_active: bool,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

impl RegionalPriority {
    pub async fn seed_defaults_if_empty() -> laravel::Result<()> {
        let count = Self::query()
            .filter(Self::deleted_at.is_null())
            .count()
            .await?;

        if count > 0 {
            return Ok(());
        }

        // 4 Program Prioritas Daerah + 4 Strategi Pembangunan Daerah (RPJMD Kabupaten Pringsewu)
        let samples: [(&str, &str, &str, &str, &str, &str, &str, &str, &str, i32, i32); 8] = [
            // PROGRAM PRIORITAS
            (
                "program",
                "PR-01",
                "Peningkatan Layanan Pendidikan dan Kesehatan",
                "Meningkatkan akses, pemerataan, dan mutu layanan pendidikan dasar serta layanan kesehatan masyarakat guna membentuk SDM Pringsewu yang unggul dan sehat.",
                "Program prioritas ini difokuskan pada peningkatan rata-rata lama sekolah, digitalisasi ruang belajar, revitalisasi fasilitas puskesmas dan RSUD, serta aksi konvergensi percepatan penurunan stunting di seluruh 9 kecamatan Kabupaten Pringsewu.",
                "graduation",
                "RPJMD 2025–2029",
                "IPM > 73,50 & Prevalensi Stunting < 12%",
                "Dinas Pendidikan & Kebudayaan, Dinas Kesehatan, BAPPERIDA (Bidang PPM)",
                86,
                1,
            ),
            (
                "program",
                "PR-02",
                "Pemberdayaan UMKM, Petani, dan Industri Kreatif",
                "Penguatan daya saing usaha mikro, kecil, menengah (UMKM), hilirisasi pertanian pangan, serta pertumbuhan ekonomi kreatif berbasis potensi lokal Pringsewu.",
                "Mendorong transformasi UMKM naik kelas melalui kemudahan akses pembiayaan, sertifikasi produk halal & PIRT, perluasan pemasaran digital, modernisasi sarana pertanian irigasi Way Sekampung, serta pengembangan sentra kerajinan wastra Tapis khas Pringsewu.",
                "store",
                "RPJMD 2025–2029",
                "Pertumbuhan Ekonomi > 5,50% & 12.500+ UMKM Aktif",
                "Dinas Koperindag, Dinas Pertanian, BAPPERIDA (Bidang PSDA)",
                82,
                2,
            ),
            (
                "program",
                "PR-03",
                "Infrastruktur Dasar & Konektivitas Wilayah",
                "Pembangunan dan pemeliharaan jalan mantap, jembatan penghubung antar pekon, akses air minum layak, serta sanitasi lingkungan yang berkelanjutan.",
                "Diarahkan pada peningkatan kemantapan jaringan jalan kabupaten penopang sentra produksi pertanian, penataan kawasan perkotaan Pringsewu dan Gadingrejo, pengelolaan drainase anti-banjir, serta optimalisasi jaringan irigasi kawasan strategis Bendungan Way Sekampung.",
                "building",
                "RPJMD 2025–2029",
                "Jalan Mantap >= 86% & Akses Air Layak >= 92%",
                "Dinas PUPR, Dinas Perkim, BAPPERIDA (Bidang IPW)",
                84,
                3,
            ),
            (
                "program",
                "PR-04",
                "Tata Kelola Pemerintahan Digital & Inovasi Daerah",
                "Transformasi layanan publik berbasis elektronik (SPBE), penguatan Satu Data Pringsewu, dan akselerasi ekosistem riset serta inovasi daerah.",
                "Memperkuat akuntabilitas kinerja instansi (SAKIP predikat A), keterbukaan informasi publik, percepatan layanan perizinan terpadu, serta pendampingan inovasi perangkat daerah dan masyarakat untuk mempertahankan predikat Kabupaten Sangat Inovatif.",
                "shield",
                "RPJMD 2025–2029",
                "SAKIP Predikat A & Indeks Inovasi Daerah (IID) Sangat Inovatif",
                "Sekretariat Daerah, Diskominfo, BAPPERIDA (Bidang PPE & RIDA)",
                90,
                4,
            ),
            // STRATEGI PEMBANGUNAN
            (
                "strategi",
                "01",
                "Pengembangan SDM Berkualitas & Berdaya Saing",
                "Meningkatkan mutu pendidikan, layanan kesehatan primer, pengendalian stunting, serta pelatihan keterampilan tenaga kerja muda Pringsewu.",
                "Sinergi lintas sektor antara perangkat daerah, sekolah, puskesmas, posyandu, dan perguruan tinggi lokal untuk memastikan setiap warga memperoleh layanan dasar bermutu.",
                "graduation",
                "RPJMD 2025–2029",
                "SDM Unggul & Sehat",
                "Bidang PPM BAPPERIDA",
                88,
                1,
            ),
            (
                "strategi",
                "02",
                "Penguatan Ekonomi Kerakyatan & Hilirisasi",
                "Mendorong produktivitas UMKM, pertanian pangan berkelanjutan, pariwisata lokal, dan ekonomi kreatif yang inklusif.",
                "Mengintegrasikan rantai nilai dari hulu pertanian hingga pemasaran produk olahan UMKM agar nilai tambah ekonomi dinikmati langsung oleh masyarakat pekon.",
                "store",
                "RPJMD 2025–2029",
                "Ekonomi Inklusif & Mandiri",
                "Bidang PSDA BAPPERIDA",
                84,
                2,
            ),
            (
                "strategi",
                "03",
                "Percepatan Infrastruktur Dasar & Tata Ruang Lestari",
                "Mempercepat konektivitas antar wilayah, sanitasi layak, air bersih, dan penataan ruang berbasis mitigasi lingkungan.",
                "Menyelaraskan pembangunan fisik dengan Rencana Tata Ruang Wilayah (RTRW) dan daya dukung lingkungan hidup Kabupaten Pringsewu.",
                "building",
                "RPJMD 2025–2029",
                "Wilayah Terhubung & Lestari",
                "Bidang IPW BAPPERIDA",
                82,
                3,
            ),
            (
                "strategi",
                "04",
                "Peningkatan Layanan Publik & Tata Kelola Akuntabel",
                "Mewujudkan birokrasi adaptif, transparan, berbasis data spasial & sektoral, serta responsif terhadap aspirasi warga.",
                "Optimalisasi e-Planning, Satu Data Pringsewu, dan inovasi layanan publik yang cepat, mudah diakses, dan bebas pungli.",
                "shield",
                "RPJMD 2025–2029",
                "Good Governance & Inovatif",
                "Bidang PPE & RIDA BAPPERIDA",
                91,
                4,
            ),
        ];

        for (
            kind,
            code,
            title,
            summary,
            details,
            icon_key,
            period_label,
            target_outcome,
            lead_opd,
            progress_percent,
            sort_order,
        ) in samples
        {
            let default_img = match code {
                "PR-01" => Some("https://images.unsplash.com/photo-1576091160550-2173dba999ef?auto=format&fit=crop&w=1000&q=80".to_owned()),
                "PR-02" => Some("https://images.unsplash.com/photo-1500937386664-56d1dfef3854?auto=format&fit=crop&w=1000&q=80".to_owned()),
                "PR-03" => Some("/images/hero/hero_way_sekampung.jpg".to_owned()),
                "PR-04" => Some("/images/hero/hero_welcome_arch.jpg".to_owned()),
                _ => None,
            };

            create!(Self {
                kind,
                code,
                title,
                summary,
                details,
                image_path: default_img,
                icon_key,
                period_label,
                target_outcome: Some(target_outcome.to_owned()),
                lead_opd: Some(lead_opd.to_owned()),
                progress_percent,
                sort_order,
                is_active: true,
            })
            .await?;
        }

        Ok(())
    }
}
