use laravel::model::{create, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde_json::json;

#[model]
pub struct AgencyTupoksi {
    pub id: Uuid,
    pub hero_title: String,
    pub hero_subtitle: String,
    pub main_duty: String,
    pub legal_basis: String,
    pub official_functions_json: String,
    pub unit_duties_json: String,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

impl AgencyTupoksi {
    pub async fn current_or_seed() -> laravel::Result<Self> {
        if let Some(existing) = Self::query()
            .filter(Self::deleted_at.is_null())
            .order_by(Self::created_at.asc())
            .first()
            .await?
        {
            return Ok(existing);
        }

        let default_functions = json!([
            {
                "number": "01",
                "text": "Penyelenggaraan perumusan kebijakan teknis fungsi penunjang urusan pemerintah bidang perencanaan pembangunan, riset dan inovasi daerah"
            },
            {
                "number": "02",
                "text": "Pembinaan dan pelaksanaan tugas pada BAPPERIDA"
            },
            {
                "number": "03",
                "text": "Pelaksanaan tugas lain yang diberikan oleh Bupati pada BAPPERIDA"
            },
            {
                "number": "04",
                "text": "Pelaksanaan fungsi lain sesuai tugas pokok dan fungsi yang diberikan oleh Bupati"
            }
        ]);

        let default_units = json!([
            {
                "code": "SEKRETARIAT",
                "unit": "Sekretariat Badan",
                "head": "Membantu Kepala Badan dalam pengoordinasian penyusunan rencana program, pembinaan administrasi, umum, dan keuangan.",
                "duties": [
                    "Pengoordinasian penyusunan program kerja tahunan dan laporan akuntabilitas kinerja (SAKIP).",
                    "Pengelolaan urusan kepegawaian, surat-menyurat, kehumasan, dan perlengkapan rumah tangga dinas.",
                    "Pengelolaan administrasi keuangan, verifikasi perbendaharaan, dan akuntansi belanja daerah.",
                    "Pengoordinasian tugas Jabatan Fungsional Perencana dan Analis Keuangan Pusat & Daerah."
                ]
            },
            {
                "code": "PPE",
                "unit": "Bidang Perencanaan, Pengendalian dan Evaluasi (PPE)",
                "head": "Melaksanakan perumusan kebijakan perencanaan makro, penyelarasan program, serta evaluasi pembangunan daerah.",
                "duties": [
                    "Penyusunan dokumen RPJPD, RPJMD, dan RKPD Kabupaten Pringsewu.",
                    "Pengendalian konsistensi perencanaan dan penganggaran lintas sektor.",
                    "Evaluasi berkala capaian indikator kinerja pembangunan daerah.",
                    "Pengelolaan satu data perencanaan dan sistem informasi pembangunan daerah."
                ]
            },
            {
                "code": "IPW",
                "unit": "Bidang Infrastruktur dan Pengembangan Wilayah (IPW)",
                "head": "Melaksanakan perencanaan bidang infrastruktur konektivitas, tata ruang wilayah, dan kawasan permukiman.",
                "duties": [
                    "Penyelarasan Rencana Tata Ruang Wilayah (RTRW) dan RDTR kabupaten.",
                    "Perencanaan pembangunan jaringan jalan jembatan dan konektivitas antardaerah.",
                    "Penyusunan program penyediaan air minum, sanitasi, dan perumahan rakyat.",
                    "Pengoordinasian mitigasi tata kelola kawasan rawan bencana."
                ]
            },
            {
                "code": "PPM",
                "unit": "Bidang Pemerintahan dan Pembangunan Manusia (PPM)",
                "head": "Melaksanakan pengoordinasian perencanaan bidang pendidikan, kesehatan prima, dan kesejahteraan masyarakat.",
                "duties": [
                    "Penyelarasan program pendidikan tuntas dan peningkatan derajat kesehatan masyarakat.",
                    "Pengoordinasian terpadu percepatan penurunan stunting dan penanggulangan kemiskinan.",
                    "Sinkronisasi perencanaan urusan pemerintahan pekon/desa dan ketertiban umum.",
                    "Monitoring dan evaluasi program perlindungan perempuan dan anak."
                ]
            },
            {
                "code": "PSDA",
                "unit": "Bidang Perekonomian dan Sumber Daya Alam (PSDA)",
                "head": "Melaksanakan perencanaan pembangunan sektor agribisnis, industri UMKM, dan ketahanan pangan.",
                "duties": [
                    "Penyusunan strategi penguatan rantai pasok komoditas pertanian dan perkebunan.",
                    "Fasilitasi pengembangan iklim investasi, perdagangan, dan UMKM naik kelas.",
                    "Perencanaan pengelolaan sumber daya alam dan ketahanan pangan berkelanjutan.",
                    "Penguatan koordinasi pembiayaan pembangunan daerah non-APBD."
                ]
            },
            {
                "code": "RIDA",
                "unit": "Bidang Riset dan Inovasi Daerah (RIDA)",
                "head": "Melaksanakan penyelenggaraan riset terapan, fasilitasi inovasi daerah, dan kemitraan iptek.",
                "duties": [
                    "Penyelenggaraan riset ilmiah kebijakan berbasis bukti (evidence-based policy).",
                    "Pengelolaan penjaringan inovasi daerah (Indeks Inovasi Daerah / IID).",
                    "Fasilitasi perlindungan kekayaan intelektual (HAKI) bagi para inovator daerah.",
                    "Penyebarluasan dan pemanfaatan teknologi tepat guna bagi masyarakat."
                ]
            }
        ]);

        create!(AgencyTupoksi {
            hero_title: "Tugas Pokok & Fungsi (TUPOKSI)",
            hero_subtitle: "Pedoman kewenangan kedinasan BAPPERIDA Kabupaten Pringsewu dalam penyusunan kebijakan, koordinasi pelaksanaan, riset terpadu, dan inovasi daerah.",
            main_duty: "BAPPERIDA Pringsewu mempunyai tugas membantu Bupati dalam penyusunan kebijakan dan pengkoordinasian terhadap pelaksanaan tugas di bidang perencanaan pembangunan, riset dan inovasi daerah.",
            legal_basis: "Berdasarkan Peraturan Bupati Pringsewu Nomor 38 Tahun 2025 tentang Struktur Organisasi dan Tata Kerja.",
            official_functions_json: default_functions.to_string(),
            unit_duties_json: default_units.to_string(),
        })
        .await
    }
}
