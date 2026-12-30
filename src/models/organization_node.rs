use laravel::model::{create, model, update};
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde_json::json;

use crate::models::Employee;

#[model]
pub struct OrganizationNode {
    pub id: Uuid,
    pub employee_id: Option<Uuid>,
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

    /// Integrasi 1 Sumber Data Pokok:
    /// Menghubungkan record OrganizationNode existing ke tabel `employees` via `employee_id`,
    /// menyalin NIP yang sudah ada di pejabat ke data pokok pegawai (jika masih kosong),
    /// dan melengkapi pangkat/golongan pada node dari data pokok pegawai.
    pub async fn sync_with_employees() -> laravel::Result<()> {
        Employee::seed_defaults_if_empty().await?;
        Self::seed_defaults_if_empty().await?;

        let mut nodes = Self::query()
            .filter(Self::deleted_at.is_null())
            .order_by(Self::sort_order.asc())
            .get()
            .await?;

        let needs_link = nodes.iter().any(|n| n.employee_id.is_none());
        if !needs_link {
            return Ok(());
        }

        let mut employees = Employee::query()
            .filter(Employee::deleted_at.is_null())
            .order_by(Employee::sort_order.asc())
            .get()
            .await?;

        for node in &mut nodes {
            if node.employee_id.is_some() {
                continue;
            }
            let node_core = normalize_person_core_name(&node.official_name);
            if node_core.is_empty() {
                continue;
            }

            if let Some(emp) = employees.iter_mut().find(|e| {
                let emp_core = normalize_person_core_name(&e.name);
                names_match(&node_core, &emp_core)
            }) {
                let emp_id = emp.id;
                let emp_rank = emp.rank_grade.trim().to_owned();
                let node_nip = node.nip.trim().to_owned();

                // Backfill NIP dari Pejabat/SOTK ke Data Pokok Pegawai jika belum terisi
                let emp_missing_nip = emp
                    .nip
                    .as_deref()
                    .map(|s| s.trim().is_empty())
                    .unwrap_or(true);
                if emp_missing_nip && !node_nip.is_empty() {
                    update!(*emp {
                        nip: Some(node_nip),
                    })
                    .await?;
                }

                // Hubungkan node ke employee_id & lengkapi rank_grade jika masih kosong
                let next_rank = node.rank_grade.clone().or_else(|| {
                    if emp_rank.is_empty() {
                        None
                    } else {
                        Some(emp_rank)
                    }
                });

                update!(*node {
                    employee_id: Some(emp_id),
                    rank_grade: next_rank,
                })
                .await?;
            }
        }

        Ok(())
    }

    /// Sinkronisasi otomatis: saat identitas pokok pegawai diubah di `/admin/profil/statistik-pegawai`,
    /// semua posisi pada Struktur Organisasi & Profil Pejabat yang terhubung otomatis diperbarui.
    pub async fn sync_from_employee(
        emp: &Employee,
        updated_by: Option<Uuid>,
    ) -> laravel::Result<()> {
        let mut linked_nodes = Self::query()
            .filter(Self::deleted_at.is_null() & Self::employee_id.eq(Some(emp.id)))
            .get()
            .await?;

        let synced_nip = emp.nip.clone().unwrap_or_default();
        let synced_rank = {
            let trimmed = emp.rank_grade.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_owned())
            }
        };

        for node in &mut linked_nodes {
            update!(*node {
                official_name: emp.name.clone(),
                nip: synced_nip.clone(),
                rank_grade: synced_rank.clone(),
                updated_by,
            })
            .await?;
        }

        Ok(())
    }
}

fn normalize_person_core_name(raw: &str) -> String {
    let before_comma = raw.split(',').next().unwrap_or(raw);
    let cleaned = before_comma
        .replace('.', " ")
        .to_ascii_lowercase();
    let prefixes = ["dr", "ir", "h", "hj", "drs", "dra", "prof"];
    let tokens: Vec<&str> = cleaned
        .split_whitespace()
        .skip_while(|t| prefixes.contains(t))
        .collect();
    tokens.join(" ")
}

fn names_match(a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    // Tangani perbedaan tipis ejaan huruf terakhir seperti "siti rahmah" vs "siti rahma"
    let a_words: Vec<&str> = a.split_whitespace().collect();
    let b_words: Vec<&str> = b.split_whitespace().collect();
    if a_words.len() != b_words.len() || a_words.is_empty() {
        return false;
    }
    a_words.iter().zip(b_words.iter()).all(|(wa, wb)| {
        wa == wb
            || (wa.len() >= 4 && wb.len() >= 4 && (wa.starts_with(wb) || wb.starts_with(wa)))
    })
}
