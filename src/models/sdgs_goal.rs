use laravel::model::{create, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model(table = "sdgs_goals")]
pub struct SdgsGoal {
    pub id: Uuid,
    pub goal_number: i32,
    pub pillar: String,
    pub title: String,
    #[default]
    pub color_hex: String,
    #[default]
    pub target_percent: f64,
    #[default]
    pub achieved_percent: f64,
    #[default]
    pub indicators_count: i32,
    #[default]
    pub indicators_achieved: i32,
    #[default]
    pub data_year: i32,
    pub summary: String,
    pub priority_programs: Option<String>,
    #[default]
    pub lead_opd: String,
    #[default]
    pub is_priority: bool,
    #[default]
    pub is_active: bool,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

impl SdgsGoal {
    pub async fn seed_defaults_if_empty() -> laravel::Result<()> {
        let count = Self::query()
            .filter(Self::deleted_at.is_null())
            .count()
            .await?;

        if count > 0 {
            return Ok(());
        }

        // 17 Tujuan Pembangunan Berkelanjutan (TPB/SDGs) — RAD SDGs Kabupaten Pringsewu (Perbup No. 23/2022)
        // (goal_number, pillar, title, color_hex, target%, achieved%, total_ind, achieved_ind, is_priority, summary, programs, lead_opd)
        let goals: [(i32, &str, &str, &str, f64, f64, i32, i32, bool, &str, &str, &str); 17] = [
            (
                1,
                "sosial",
                "Tanpa Kemiskinan",
                "#E5243B",
                92.0,
                83.5,
                10,
                8,
                true,
                "Penurunan angka kemiskinan dan penghapusan kemiskinan ekstrem melalui perlindungan sosial tepat sasaran serta pemberdayaan ekonomi keluarga miskin di 9 kecamatan.",
                "Verifikasi & pemutakhiran DTKS/Regsosek; Bantuan Sosial & Pemberdayaan KPM; Bedah Rumah Tidak Layak Huni (RTLH); Pelatihan kewirausahaan keluarga rentan.",
                "Dinas Sosial, BAPPERIDA, Dinas PMD",
            ),
            (
                2,
                "sosial",
                "Tanpa Kelaparan",
                "#DDA63A",
                85.0,
                81.0,
                8,
                6,
                true,
                "Penguatan ketahanan pangan daerah berbasis surplus beras Gadingrejo–Pagelaran, diversifikasi pangan lokal, serta percepatan penurunan prevalensi stunting balita.",
                "Perlindungan LP2B & intensifikasi padi sawah; Konvergensi penurunan stunting 8 aksi; Penguatan cadangan pangan pekon & pekarangan pangan lestari (P2L).",
                "Dinas Ketahanan Pangan, Dinas Pertanian, Dinas Kesehatan",
            ),
            (
                3,
                "sosial",
                "Kehidupan Sehat dan Sejahtera",
                "#4C9F38",
                90.0,
                86.4,
                12,
                10,
                true,
                "Peningkatan derajat kesehatan masyarakat melalui cakupan JKN Universal Health Coverage (UHC), penurunan AKI/AKB, imunisasi dasar lengkap, dan layanan RSUD & Puskesmas.",
                "Peningkatan mutu Puskesmas & RSUD Pringsewu; Pembiayaan UHC bagi masyarakat tidak mampu; Posyandu integrasi layanan primer (ILP) di 131 pekon/kelurahan.",
                "Dinas Kesehatan, RSUD Kabupaten Pringsewu",
            ),
            (
                4,
                "sosial",
                "Pendidikan Berkualitas",
                "#C5192D",
                88.0,
                82.0,
                9,
                7,
                true,
                "Pemerataan akses pendidikan PAUD, SD, SMP yang inklusif, peningkatan rata-rata lama sekolah (RLS), serta penguatan literasi dan kompetensi pendidik daerah.",
                "Beasiswa siswa berprestasi & keluarga kurang mampu; Rehabilitasi ruang kelas & sarana TIK sekolah; Gerakan literasi daerah dan peningkatan kualitas guru.",
                "Dinas Pendidikan dan Kebudayaan",
            ),
            (
                5,
                "sosial",
                "Kesetaraan Gender",
                "#FF3A21",
                84.0,
                79.5,
                6,
                5,
                false,
                "Pengarusutamaan gender (PUG) dalam perencanaan anggaran daerah, perlindungan perempuan dan anak dari kekerasan, serta penguatan peran perempuan di sektor ekonomi.",
                "Pengembangan Kabupaten Layak Anak (KLA); Layanan UPTD PPA; Penguatan kelompok usaha perempuan & ekonomi keluarga.",
                "Dinas P3AP2KB, BAPPERIDA",
            ),
            (
                6,
                "lingkungan",
                "Air Bersih dan Sanitasi Layak",
                "#26BDE2",
                86.0,
                78.5,
                7,
                5,
                true,
                "Perluasan akses air minum layak dan aman serta sanitasi total berbasis masyarakat (STBM) guna mendukung kesehatan lingkungan dan pencegahan stunting.",
                "Pembangunan SPAM perdesaan & jaringan PDAM Way Sekampung; Program PAMSIMAS dan deklarasi Open Defecation Free (ODF) di seluruh pekon.",
                "Dinas PUPR, Dinas Perkim, Dinas Kesehatan",
            ),
            (
                7,
                "ekonomi",
                "Energi Bersih dan Terjangkau",
                "#FCC30B",
                80.0,
                74.0,
                4,
                3,
                false,
                "Peningkatan rasio elektrifikasi rumah tangga, efisiensi energi pada fasilitas publik, serta pemanfaatan energi terbarukan berbasis potensi lokal.",
                "Penerangan Jalan Umum Tenaga Surya (PJU-TS); Pemanfaatan biogas limbah peternakan; Koordinasi perluasan jaringan listrik desa.",
                "Dinas PUPR, Dinas Lingkungan Hidup",
            ),
            (
                8,
                "ekonomi",
                "Pekerjaan Layak dan Pertumbuhan Ekonomi",
                "#A21942",
                85.0,
                82.5,
                8,
                7,
                true,
                "Mendorong pertumbuhan ekonomi inklusif berbasis pertanian, perikanan, perdagangan, dan 11.215+ pelaku UMKM serta penurunan tingkat pengangguran terbuka.",
                "Fasilitasi permodalan & sertifikasi halal UMKM; Pelatihan vokasi dan Balai Latihan Kerja (BLK); Pengembangan pasar rakyat & agrowisata.",
                "Dinas Koperindag, Dinas Tenaga Kerja, DPMPTSP",
            ),
            (
                9,
                "ekonomi",
                "Industri, Inovasi, dan Infrastruktur",
                "#FD6925",
                84.0,
                77.8,
                7,
                5,
                true,
                "Pembangunan infrastruktur jalan mantap, jaringan irigasi strategis Bendungan Way Sekampung, transformasi digital, serta penguatan ekosistem riset dan inovasi daerah.",
                "Peningkatan kemantapan jalan kabupaten penopang sentra produksi; Inkubasi inovasi daerah (IID); Perluasan konektivitas digital pekon.",
                "Dinas PUPR, BAPPERIDA (Bidang IPW & RIDA), Diskominfo",
            ),
            (
                10,
                "ekonomi",
                "Berkurangnya Kesenjangan",
                "#DD1367",
                82.0,
                78.0,
                5,
                4,
                false,
                "Menjaga pemerataan pembangunan antar-kecamatan dan ketimpangan pendapatan (Rasio Gini tetap rendah) melalui alokasi anggaran berbasis kewilayahan.",
                "Pemerataan infrastruktur dasar wilayah selatan & utara (Pardasuka & Pagelaran Utara); Penguatan BUMDes/BUMPekon inklusif.",
                "BAPPERIDA, BPKAD, Dinas PMD",
            ),
            (
                11,
                "lingkungan",
                "Kota dan Permukiman yang Berkelanjutan",
                "#FD9D24",
                82.0,
                76.2,
                7,
                5,
                false,
                "Penataan kawasan perkotaan Pringsewu–Gadingrejo yang tertib ruang, pengurangan kawasan kumuh, ruang terbuka hijau publik, serta ketangguhan terhadap bencana.",
                "Penataan RTH & taman kota; Penanganan kawasan permukiman kumuh; Penguatan Desa/Pekon Tangguh Bencana (Destana).",
                "Dinas Perkim, Dinas PUPR, BPBD",
            ),
            (
                12,
                "lingkungan",
                "Konsumsi dan Produksi yang Bertanggung Jawab",
                "#BF8B2E",
                78.0,
                71.5,
                5,
                3,
                false,
                "Pengelolaan sampah terpadu berbasis prinsip 3R (Reduce, Reuse, Recycle), bank sampah masyarakat, serta praktik pertanian ramah lingkungan.",
                "Optimalisasi TPS3R & bank sampah pekon; Pengurangan plastik sekali pakai di instansi pemerintah; Pertanian organik berkelanjutan.",
                "Dinas Lingkungan Hidup, Dinas Pertanian",
            ),
            (
                13,
                "lingkungan",
                "Penanganan Perubahan Iklim",
                "#3F7E44",
                80.0,
                73.0,
                4,
                3,
                false,
                "Penguatan kapasitas adaptasi dan mitigasi dampak perubahan iklim, pengendalian risiko banjir & kekeringan, serta inventarisasi emisi gas rumah kaca daerah.",
                "Program Kampung Iklim (ProKlim); Normalisasi sungai & drainase pengendali banjir; Edukasi kesiapsiagaan bencana hidrometeorologi.",
                "Dinas Lingkungan Hidup, BPBD",
            ),
            (
                14,
                "lingkungan",
                "Ekosistem Lautan & Perairan",
                "#0A97D9",
                78.0,
                75.0,
                3,
                2,
                false,
                "Pengelolaan berkelanjutan ekosistem perairan darat, daerah aliran sungai Way Sekampung, serta budidaya perikanan air tawar yang ramah lingkungan.",
                "Konservasi sempadan sungai & waduk; Restocking benih ikan lokal; Pembinaan budidaya perikanan air tawar berkelanjutan.",
                "Dinas Perikanan, Dinas Lingkungan Hidup",
            ),
            (
                15,
                "lingkungan",
                "Ekosistem Daratan",
                "#56C02B",
                80.0,
                74.5,
                5,
                4,
                false,
                "Pelestarian kawasan lindung, rehabilitasi lahan kritis hulu Way Sekampung, penghijauan wilayah, serta perlindungan keanekaragaman hayati lokal.",
                "Penghijauan daerah tangkapan air (catchment area) Pagelaran Utara & Pardasuka; Perlindungan kawasan hutan lindung bersama masyarakat.",
                "Dinas Lingkungan Hidup, Dinas Pertanian",
            ),
            (
                16,
                "hukum",
                "Perdamaian, Keadilan, dan Kelembagaan yang Tangguh",
                "#00689D",
                90.0,
                87.2,
                8,
                7,
                true,
                "Penguatan tata kelola pemerintahan yang bersih, akuntabel, transparan (SAKIP, SPBE, keterbukaan informasi publik), serta layanan administrasi kependudukan yang cepat.",
                "Digitalisasi pelayanan publik & SPBE; Peningkatan kepemilikan akta kelahiran & KTP-el; Penguatan APIP, zona integritas, dan keterbukaan PPID.",
                "Setda, Inspektorat, Disdukcapil, Diskominfo",
            ),
            (
                17,
                "hukum",
                "Kemitraan untuk Mencapai Tujuan",
                "#19486A",
                86.0,
                82.0,
                7,
                6,
                false,
                "Sinergi multi-pihak (Pemerintah, Akademisi, Pelaku Usaha/CSR, dan Masyarakat Sipil) serta integrasi Satu Data Pringsewu untuk pemantauan capaian RAD SDGs.",
                "Forum TJSLP/CSR Kabupaten Pringsewu; Kolaborasi riset kampus; Integrasi portal Satu Data Pringsewu & pelaporan RAD TPB/SDGs tahunan.",
                "BAPPERIDA, Diskominfo, BPS Kabupaten Pringsewu",
            ),
        ];

        for (
            num,
            pillar,
            title,
            color,
            target,
            achieved,
            ind_total,
            ind_done,
            is_priority,
            summary,
            programs,
            opd,
        ) in goals
        {
            create!(Self {
                goal_number: num,
                pillar,
                title,
                color_hex: color,
                target_percent: target,
                achieved_percent: achieved,
                indicators_count: ind_total,
                indicators_achieved: ind_done,
                data_year: 2025,
                summary,
                priority_programs: Some(programs.to_owned()),
                lead_opd: opd,
                is_priority,
                is_active: true,
            })
            .await?;
        }

        Ok(())
    }
}

#[model(table = "sdgs_partnerships")]
pub struct SdgsPartnership {
    pub id: Uuid,
    #[default]
    pub platform_type: String,
    pub partner_name: String,
    #[default]
    pub role_label: String,
    pub program_focus: Option<String>,
    pub description: String,
    #[default]
    pub accent_color: String,
    pub website_url: Option<String>,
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

impl SdgsPartnership {
    pub async fn seed_defaults_if_empty() -> laravel::Result<()> {
        let count = Self::query()
            .filter(Self::deleted_at.is_null())
            .count()
            .await?;

        if count > 0 {
            return Ok(());
        }

        // 4 Platform Partisipasi Pembangunan + contoh mitra konkret Kabupaten Pringsewu
        let defaults: [(&str, &str, &str, &str, &str, &str, Option<&str>, i32); 6] = [
            (
                "pemerintah",
                "Pemerintah Daerah & Perangkat Daerah (OPD)",
                "Koordinator & Pelaksana Program RAD TPB/SDGs",
                "Integrasi target 17 Tujuan SDGs ke dalam RPJMD, RKPD, Renstra OPD & APBD",
                "Sinergi seluruh Perangkat Daerah Kabupaten Pringsewu di bawah koordinasi BAPPERIDA dalam mengawal pencapaian indikator RAD TPB/SDGs sesuai Perbup No. 23 Tahun 2022.",
                "#024425",
                None,
                1,
            ),
            (
                "akademisi",
                "Akademisi, Pakar & Perguruan Tinggi Mitra",
                "Kajian Ilmiah, Riset & Evaluasi Independen",
                "Riset kemiskinan ekstrem, konvergensi stunting, inovasi daerah & evaluasi RAD",
                "Kolaborasi bersama perguruan tinggi di Pringsewu dan Provinsi Lampung (UMPRI, Universitas Aisyah Pringsewu, UNILA, ITERA) untuk kajian berbasis data dan pendampingan inovasi.",
                "#0369a1",
                None,
                2,
            ),
            (
                "usaha_csr",
                "Filantropi, Pelaku Usaha & Forum TJSLP/CSR",
                "Sinergi Pembiayaan Non-APBD & Pemberdayaan",
                "Bedah RTLH, sanitasi layak, pelatihan UMKM, sertifikasi halal & penghijauan",
                "Penyelarasan program Tanggung Jawab Sosial dan Lingkungan Perusahaan (TJSLP/CSR) BUMN, BUMD, perbankan, dan pelaku usaha lokal untuk mempercepat target SDGs daerah.",
                "#b45309",
                None,
                3,
            ),
            (
                "masyarakat",
                "Organisasi Kemasyarakatan, 131 Pekon & Media",
                "Partisipasi Warga, SDGs Desa & Transparansi",
                "SDGs Desa, Posyandu ILP, Bank Sampah 3R, Pekon Tangguh Bencana",
                "Pelibatan aktif pemerintah pekon, PKK, organisasi perempuan, komunitas pemuda, dan media massa lokal dalam mengawal keterbukaan informasi dan dampak nyata pembangunan.",
                "#006c3a",
                None,
                4,
            ),
            (
                "usaha_csr",
                "Forum TJSLP Kabupaten Pringsewu",
                "Mitra Konkret • Kolaborasi CSR Multi-Sektor",
                "Bantuan sarana air bersih, RTLH & dukungan peralatan pelaku UMKM",
                "Wadah koordinasi resmi pemerintah daerah dan dunia usaha untuk menyalurkan program CSR agar selaras dengan lokus prioritas penurunan kemiskinan dan stunting di 9 kecamatan.",
                "#b45309",
                None,
                5,
            ),
            (
                "akademisi",
                "Kolaborasi Kampus Pringsewu (UMPRI & UAP)",
                "Mitra Konkret • KKN Tematik SDGs & Kesehatan",
                "Pendampingan kader Posyandu, edukasi gizi balita & digitalisasi UMKM pekon",
                "Program pengabdian masyarakat dan Kuliah Kerja Nyata (KKN) tematik mahasiswa yang difokuskan pada lokus pekon prioritas stunting dan pengembangan ekonomi kreatif lokal.",
                "#0369a1",
                None,
                6,
            ),
        ];

        for (ptype, name, role, focus, desc, color, url, order) in defaults {
            create!(Self {
                platform_type: ptype,
                partner_name: name,
                role_label: role,
                program_focus: Some(focus.to_owned()),
                description: desc,
                accent_color: color,
                website_url: url.map(|u| u.to_owned()),
                sort_order: order,
                is_active: true,
            })
            .await?;
        }

        Ok(())
    }
}
