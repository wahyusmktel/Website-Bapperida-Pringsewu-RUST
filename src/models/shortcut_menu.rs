use laravel::model::{create, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model]
pub struct ShortcutMenu {
    pub id: Uuid,
    pub title: String,
    pub subtitle: Option<String>,
    pub icon_path: String,
    pub link_url: String,
    #[default]
    pub open_in_new_tab: bool,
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

impl ShortcutMenu {
    pub async fn seed_defaults_if_empty() -> laravel::Result<()> {
        let count = Self::query()
            .filter(Self::deleted_at.is_null())
            .count()
            .await?;

        if count > 0 {
            return Ok(());
        }

        let defaults: [(&str, &str, &str, &str, bool, i32); 16] = [
            (
                "Capaian Pembangunan",
                "Monitoring kinerja & realisasi pembangunan daerah",
                "/images/shortcuts/01-capaian-pembangunan.png",
                "/capaian-pembangunan",
                false,
                1,
            ),
            (
                "Prioritas Daerah",
                "Program unggulan & arah kebijakan RPJMD Pringsewu",
                "/images/shortcuts/02-prioritas-daerah.png",
                "/prioritas-daerah",
                false,
                2,
            ),
            (
                "Prioritas Nasional",
                "Sinkronisasi program strategis nasional di daerah",
                "/images/shortcuts/03-prioritas-nasional.png",
                "/prioritas-nasional",
                false,
                3,
            ),
            (
                "Potensi Daerah",
                "Pemetaan komoditas & keunggulan wilayah Pringsewu",
                "/images/shortcuts/04-potensi-daerah.png",
                "/potensi-daerah",
                false,
                4,
            ),
            (
                "SDGs",
                "Tujuan pembangunan berkelanjutan Kabupaten Pringsewu",
                "/images/shortcuts/05-sdgs.png",
                "/dokumen/kajian",
                false,
                5,
            ),
            (
                "Stunting",
                "Aksi konvergensi percepatan penurunan stunting",
                "/images/shortcuts/06-stunting.png",
                "/berita/ppm",
                false,
                6,
            ),
            (
                "SPM",
                "Standar Pelayanan Minimal urusan wajib dasar",
                "/images/shortcuts/07-spm.png",
                "/laporan/lakip",
                false,
                7,
            ),
            (
                "Kemiskinan",
                "Program terpadu penanggulangan kemiskinan ekstrem",
                "/images/shortcuts/08-kemiskinan.png",
                "/berita/ppm",
                false,
                8,
            ),
            (
                "IKM",
                "Survei Indeks Kepuasan Masyarakat layanan publik",
                "/images/shortcuts/09-ikm.png",
                "/layanan",
                false,
                9,
            ),
            (
                "GIS",
                "Sistem Informasi Geografis & tata ruang daerah",
                "/images/shortcuts/10-gis.png",
                "/gis",
                false,
                10,
            ),
            (
                "Riset dan Inovasi",
                "Ekosistem riset, IID & inovasi daerah (RIDA)",
                "/images/shortcuts/11-riset-inovasi.png",
                "/laporan/iid",
                false,
                11,
            ),
            (
                "SWARA BAPPERIDA",
                "Kanal publikasi video & podcast resmi BAPPERIDA",
                "/images/shortcuts/12-swara-bapperida.png",
                "https://www.youtube.com/@swarabapperida",
                true,
                12,
            ),
            (
                "E-Musrenbang",
                "Perencanaan partisipatif masyarakat secara elektronik",
                "/images/shortcuts/13-e-musrenbang.png",
                "/layanan",
                false,
                13,
            ),
            (
                "Jurnal",
                "Publikasi karya ilmiah & kajian penelitian daerah",
                "/images/shortcuts/14-jurnal.png",
                "/dokumen/kajian",
                false,
                14,
            ),
            (
                "Satu Data Pringsewu",
                "Portal data sektoral terpadu Kabupaten Pringsewu",
                "/images/shortcuts/15-satu-data-pringsewu.png",
                "https://satudata.pringsewukab.go.id/",
                true,
                15,
            ),
            (
                "GIS Spasial",
                "Peta tematik & informasi geospasial wilayah",
                "/images/shortcuts/16-gis-spasial.png",
                "/gis",
                false,
                16,
            ),
        ];

        for (title, subtitle, icon_path, link_url, open_in_new_tab, sort_order) in defaults {
            create!(ShortcutMenu {
                title,
                subtitle: Some(subtitle.to_owned()),
                icon_path,
                link_url,
                open_in_new_tab,
                sort_order,
                is_active: true,
            })
            .await?;
        }

        Ok(())
    }
}
