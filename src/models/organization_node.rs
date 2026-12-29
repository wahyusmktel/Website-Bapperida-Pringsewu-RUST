use laravel::model::{create, model, update};
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde_json::json;

#[model]
pub struct OrganizationNode {
    pub id: Uuid,
    pub unit_code: String,
    pub level_type: String,
    pub position_title: String,
    pub full_unit_name: String,
    pub official_name: String,
    pub nip: String,
    #[default]
    pub is_functional: bool,
    #[default]
    pub has_functional_group: bool,
    pub photo_path: Option<String>,
    pub rank_grade: Option<String>,
    pub role_category: Option<String>,
    pub scope_summary: Option<String>,
    pub education_json: Option<String>,
    pub experience_json: Option<String>,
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

impl OrganizationNode {
    pub async fn seed_defaults_if_empty() -> laravel::Result<()> {
        let count = Self::query()
            .filter(Self::deleted_at.is_null())
            .count()
            .await?;
        if count > 0 {
            return Ok(());
        }

        // Data Pejabat Resmi Sesuai Perbup No. 38 Tahun 2025 Kabupaten Pringsewu
        let defaults: &[(&str, &str, &str, &str, &str, &str, bool, bool, i32)] = &[
            (
                "KABAN",
                "kaban",
                "KABAN BAPPERIDA",
                "Kepala Badan Perencanaan Pembangunan, Riset dan Inovasi Daerah",
                "Dr. IMAM FATKUROJI, S.STP., M.IP",
                "19841110 200312 1 001",
                false,
                false,
                1,
            ),
            (
                "SEKRETARIS",
                "sekretaris",
                "SEKRETARIS",
                "Sekretaris Badan",
                "SITI RAHMAH, S.I.Kom., MM",
                "19850609 201001 2 014",
                false,
                false,
                2,
            ),
            (
                "UMPEG",
                "sekretariat_unit",
                "KASUBBAG UMPEG",
                "Sub Bagian Umum dan Kepegawaian",
                "FITRI FAULA, S.I.Kom",
                "19880429 201001 2 006",
                false,
                false,
                3,
            ),
            (
                "JF-PERENCANA",
                "sekretariat_unit",
                "JF PERENCANA AHLI MUDA",
                "Kelompok Jabatan Fungsional Perencana Sekretariat",
                "EVY SURYANI SIMATUPANG, MM",
                "19830331 201101 2 006",
                true,
                false,
                4,
            ),
            (
                "JF-KEUANGAN",
                "sekretariat_unit",
                "JF ANALIS KEUANGAN PUSAT DAN DAERAH AHLI MUDA",
                "Kelompok Jabatan Fungsional Keuangan Sekretariat",
                "FEBBY SABEL SUPRIYATNA, SE, MM",
                "19860204 201001 2 021",
                true,
                false,
                5,
            ),
            (
                "PPE",
                "bidang",
                "KABID PPE",
                "Bidang Perencanaan, Pengendalian dan Evaluasi",
                "RARA SUKMA, ST., M.P.W.K",
                "19850724 201001 2 016",
                false,
                true,
                10,
            ),
            (
                "IPW",
                "bidang",
                "KABID IPW",
                "Bidang Infrastruktur dan Pengembangan Wilayah",
                "Ir. A. ADAM ALTHUSIUS, ST., MURP.",
                "19800422 201001 1 009",
                false,
                true,
                11,
            ),
            (
                "PPM",
                "bidang",
                "KABID PPM",
                "Bidang Pemerintahan dan Pembangunan Manusia",
                "DEBIT ZULIANSYAH, ST",
                "19801012 201001 1 023",
                false,
                true,
                12,
            ),
            (
                "PSDA",
                "bidang",
                "KABID PSDA",
                "Bidang Perekonomian dan Sumber Daya Alam",
                "Ir. ERWIN SONI, ST., MM",
                "19801208 201001 1 011",
                false,
                true,
                13,
            ),
            (
                "RIDA",
                "bidang",
                "KABID RIDA",
                "Bidang Riset dan Inovasi Daerah",
                "FENNY APRILIA, S.Sos",
                "19840405 201001 2 032",
                false,
                true,
                14,
            ),
        ];

        for (code, lvl, title, full_name, official, nip, is_func, has_func, order) in defaults {
            create!(OrganizationNode {
                unit_code: *code,
                level_type: *lvl,
                position_title: *title,
                full_unit_name: *full_name,
                official_name: *official,
                nip: *nip,
                is_functional: *is_func,
                has_functional_group: *has_func,
                sort_order: *order,
                is_active: true,
            })
            .await?;
        }

        Ok(())
    }

    /// Melengkapi foto resmi, pangkat/golongan, riwayat pendidikan, pengalaman, dan fokus substansi
    /// pada data pejabat default bila kolom masih kosong (sinkron otomatis SOTK <-> Profil Pejabat).
    pub async fn enrich_official_profiles_if_missing() -> laravel::Result<()> {
        Self::seed_defaults_if_empty().await?;

        let all = Self::query()
            .filter(Self::deleted_at.is_null())
            .get()
            .await?;

        let kaban_edu = json!([
            "Doktoral Studi Pembangunan Daerah, Universitas Lampung",
            "Magister Ilmu Pemerintahan, Universitas Lampung",
            "Manajemen Sumberdaya Aparatur, Sekolah Tinggi Pemerintahan Dalam Negeri"
        ])
        .to_string();

        let kaban_exp = json!([
            "Kepala Badan Perencanaan Pembangunan Daerah Kabupaten Pringsewu",
            "Kepala Badan Perencanaan Pembangunan Daerah Kabupaten Lampung Tengah",
            "Plt. Kepala Dinas Penanaman Modal dan Pelayanan Terpadu Satu Pintu Kabupaten Lampung Tengah",
            "Sekretaris Dinas Penanaman Modal dan Pelayanan Terpadu Satu Pintu Kabupaten Lampung Tengah",
            "Kepala Bagian Protokol dan Komunikasi Pimpinan Kabupaten Lampung Tengah"
        ])
        .to_string();

        for mut node in all {
            if node.photo_path.is_some() && node.role_category.is_some() {
                continue;
            }
            let (photo, rank, role_cat, scope, edu, exp) = match node.unit_code.as_str() {
                "KABAN" => (
                    Some("/images/pejabat/imam_fatkuroji.png".to_owned()),
                    Some("Pembina Tingkat I (IV/b)".to_owned()),
                    Some("Pimpinan Tinggi Pratama".to_owned()),
                    Some("Kepala BAPPERIDA Kabupaten Pringsewu".to_owned()),
                    Some(kaban_edu.clone()),
                    Some(kaban_exp.clone()),
                ),
                "SEKRETARIS" => (
                    Some("/images/pejabat/siti_rahma.png".to_owned()),
                    None,
                    Some("Pimpinan Sekretariat".to_owned()),
                    Some("Koordinasi Administrasi, Umum, Kepegawaian & Keuangan".to_owned()),
                    None,
                    None,
                ),
                "UMPEG" => (
                    Some("/images/pejabat/fitri_faula.png".to_owned()),
                    None,
                    Some("Pejabat Pengawas".to_owned()),
                    Some("Sub Bagian Umum dan Kepegawaian".to_owned()),
                    None,
                    None,
                ),
                "JF-PERENCANA" => (
                    Some("/images/pejabat/evy_suryani.png".to_owned()),
                    None,
                    Some("Jabatan Fungsional".to_owned()),
                    Some("Perencanaan Program & Pelaporan Kinerja Sekretariat".to_owned()),
                    None,
                    None,
                ),
                "JF-KEUANGAN" => (
                    Some("/images/pejabat/febby_sabel.png".to_owned()),
                    None,
                    Some("Jabatan Fungsional".to_owned()),
                    Some("Analisis Keuangan Pusat dan Daerah Sekretariat".to_owned()),
                    None,
                    None,
                ),
                "PPE" => (
                    Some("/images/pejabat/rara_sukma.png".to_owned()),
                    None,
                    Some("Pejabat Administrator".to_owned()),
                    Some("RPJPD, RPJMD, RKPD & Pengendalian Evaluasi Kinerja".to_owned()),
                    None,
                    None,
                ),
                "IPW" => (
                    Some("/images/pejabat/adam_althusius.png".to_owned()),
                    None,
                    Some("Pejabat Administrator".to_owned()),
                    Some("Tata Ruang Wilayah, Transportasi & Sarana Permukiman".to_owned()),
                    None,
                    None,
                ),
                "PPM" => (
                    Some("/images/pejabat/debit_zuliansyah.png".to_owned()),
                    None,
                    Some("Pejabat Administrator".to_owned()),
                    Some("Pendidikan, Kesehatan, Pengentasan Stunting & Sosial".to_owned()),
                    None,
                    None,
                ),
                "PSDA" => (
                    Some("/images/pejabat/erwin_soni.png".to_owned()),
                    None,
                    Some("Pejabat Administrator".to_owned()),
                    Some("Agribisnis Pertanian, Ketahanan Pangan, UMKM & SDA".to_owned()),
                    None,
                    None,
                ),
                "RIDA" => (
                    Some("/images/pejabat/fenny_aprilia.png".to_owned()),
                    None,
                    Some("Pejabat Administrator".to_owned()),
                    Some("Riset Kebijakan, Indeks Inovasi Daerah (IID) & HAKI".to_owned()),
                    None,
                    None,
                ),
                _ => continue,
            };

            let next_photo = node.photo_path.clone().or(photo);
            let next_rank = node.rank_grade.clone().or(rank);
            let next_role_cat = node.role_category.clone().or(role_cat);
            let next_scope = node.scope_summary.clone().or(scope);
            let next_edu = node.education_json.clone().or(edu);
            let next_exp = node.experience_json.clone().or(exp);

            update!(node {
                photo_path: next_photo,
                rank_grade: next_rank,
                role_category: next_role_cat,
                scope_summary: next_scope,
                education_json: next_edu,
                experience_json: next_exp,
            })
            .await?;
        }

        Ok(())
    }
}
