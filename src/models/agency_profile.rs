use laravel::model::{create, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde_json::json;

#[model]
pub struct AgencyProfile {
    pub id: Uuid,
    pub hero_badge: String,
    pub hero_title: String,
    pub hero_subtitle: String,
    pub slogan: String,
    pub motto_label: String,
    pub motto_description: String,
    pub history_label: String,
    pub history_title: String,
    pub history_body: String,
    pub official_name: String,
    pub agency_type: String,
    pub latest_regulation: String,
    pub core_focus: String,
    pub office_address: String,
    pub main_commitment: String,
    pub legal_basics_json: String,
    pub scope_points_json: String,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

impl AgencyProfile {
    pub async fn current_or_seed() -> laravel::Result<Self> {
        if let Some(existing) = Self::query()
            .filter(Self::deleted_at.is_null())
            .order_by(Self::created_at.asc())
            .first()
            .await?
        {
            return Ok(existing);
        }

        let default_legal_basics = json!([
            {
                "code": "UU No. 48 / 2008",
                "title": "Pembentukan Kabupaten Pringsewu di Provinsi Lampung (Pemekaran Kab. Tanggamus)"
            },
            {
                "code": "UU No. 23 / 2014",
                "title": "Pemerintahan Daerah & Pembagian Urusan Wajib Penunjang Pemerintahan"
            },
            {
                "code": "PP No. 18 / 2016",
                "title": "Perangkat Daerah sebagai Landasan Pembentukan Struktur Kelembagaan Organisasi"
            },
            {
                "code": "Perda No. 6 / 2024",
                "title": "Perubahan Kedua Perda No. 16/2016 tentang Pembentukan BAPPERIDA Kabupaten Pringsewu"
            }
        ]);

        let default_scope_points = json!([
            {
                "number": "01",
                "title": "Perumusan Kebijakan Teknis",
                "desc": "Perumusan kebijakan teknis di bidang perencanaan pembangunan daerah, penelitian, pengembangan, pengkajian, dan penerapan inovasi daerah."
            },
            {
                "number": "02",
                "title": "Koordinasi & Sinkronisasi Perencanaan",
                "desc": "Koordinasi, sinkronisasi, dan integrasi perencanaan pembangunan lintas perangkat daerah, lintas sektor, dan kewilayahan."
            },
            {
                "number": "03",
                "title": "Pemantauan, Pengendalian & Evaluasi",
                "desc": "Pemantauan, pengendalian, dan evaluasi berkala pelaksanaan rencana pembangunan serta kinerja program prioritas daerah."
            },
            {
                "number": "04",
                "title": "Riset & Evidence-Based Policy",
                "desc": "Penyelenggaraan penelitian, pengkajian ilmiah, dan fasilitasi kebijakan berbasis bukti (evidence-based policy) untuk memecahkan isu strategis daerah."
            },
            {
                "number": "05",
                "title": "Ekosistem & Budaya Inovasi",
                "desc": "Penumbuhan, fasilitasi, pendampingan, dan pengembangan ekosistem inovasi daerah di lingkungan pemerintah daerah maupun masyarakat luas."
            },
            {
                "number": "06",
                "title": "Satu Data & Informasi Pembangunan",
                "desc": "Pengelolaan satu data perencanaan, statistik sektoral, dan sistem informasi perencanaan pembangunan daerah yang terpadu dan akuntabel."
            },
            {
                "number": "07",
                "title": "Tugas Penunjang Pemerintahan Lainnya",
                "desc": "Pelaksanaan tugas kedinasan dan fungsi penunjang urusan pemerintahan lainnya yang diberikan oleh Bupati sesuai ketentuan peraturan perundang-undangan."
            }
        ]);

        let default_history_body = concat!(
            "<p>Badan Perencanaan Pembangunan Daerah Kabupaten Pringsewu terbentuk seiring dengan lahirnya Kabupaten Pringsewu sebagai daerah otonom baru di Provinsi Lampung berdasarkan <strong>Undang-Undang Republik Indonesia Nomor 48 Tahun 2008</strong> tentang Pembentukan Kabupaten Pringsewu di Provinsi Lampung (pemekaran dari Kabupaten Tanggamus).</p>",
            "<p>Sebagai pilar penggerak pembangunan, instansi ini terus berevolusi sejalan dengan dinamika regulasi nasional melalui <strong>Undang-Undang Nomor 23 Tahun 2014</strong> tentang Pemerintahan Daerah dan <strong>Peraturan Pemerintah Nomor 18 Tahun 2016</strong> tentang Perangkat Daerah.</p>",
            "<p>Puncak perubahan kelembagaan terjadi melalui <strong>Peraturan Daerah Kabupaten Pringsewu Nomor 16 Tahun 2016</strong> yang kemudian diubah dengan Perda No. 1 Tahun 2020, dan diperbarui secara komprehensif melalui <strong>Peraturan Daerah Kabupaten Pringsewu Nomor 6 Tahun 2024</strong>. Regulasi ini secara resmi mentransformasi <strong>BAPPEDA</strong> menjadi <strong>BAPPERIDA</strong> (Badan Perencanaan Pembangunan, Riset dan Inovasi Daerah) dengan mengintegrasikan fungsi Badan Riset dan Inovasi Daerah (BRIDA) sebagai wujud komitmen kebijakan berbasis bukti (<em>evidence-based policy</em>).</p>"
        );

        create!(AgencyProfile {
            hero_badge: "Profil Lembaga Perencana Daerah",
            hero_title: "Badan Perencanaan Pembangunan, Riset dan Inovasi Daerah",
            hero_subtitle: "Mengenal peran strategis BAPPERIDA Kabupaten Pringsewu dalam memandu arah haluan pembangunan, penelitian terpadu, dan percepatan ekosistem inovasi daerah.",
            slogan: "Perencanaan Berdampak, Pembangunan Terarah, Pringsewu Makmur",
            motto_label: "Motto & Komitmen Pengabdian",
            motto_description: "Setiap garis dokumen perencanaan yang dirumuskan di BAPPERIDA bukan sekadar angka atau regulasi administratif, melainkan cetak biru kesejahteraan riil bagi seluruh lapisan warga Pringsewu dari kota hingga pelosok pekon.",
            history_label: "Sejarah & Landasan",
            history_title: "Transformasi Menuju Lembaga Perencana & Riset Terpadu",
            history_body: default_history_body,
            official_name: "BAPPERIDA Kab. Pringsewu",
            agency_type: "Badan Penunjang Urusan Pemerintahan",
            latest_regulation: "Perda No. 6 Tahun 2024",
            core_focus: "Perencanaan, Riset, Inovasi & Data",
            office_address: "Jl. Dr. Sugiri Syarief, MPH",
            main_commitment: "Memastikan setiap rupiah anggaran pembangunan daerah dialokasikan secara transparan, berbasis riset ilmiah, dan memberi dampak nyata bagi 400.000+ masyarakat Pringsewu.",
            legal_basics_json: default_legal_basics.to_string(),
            scope_points_json: default_scope_points.to_string(),
        })
        .await
    }
}
