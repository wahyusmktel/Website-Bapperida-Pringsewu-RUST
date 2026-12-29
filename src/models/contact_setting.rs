use laravel::model::{create, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model]
pub struct ContactSetting {
    pub id: Uuid,
    pub hero_title: String,
    pub hero_subtitle: String,
    pub office_address: String,
    pub office_hours: String,
    pub office_phone: String,
    pub call_center: String,
    pub office_email: String,
    pub website_url: String,
    pub instagram_handle: String,
    pub instagram_url: String,
    pub instagram_desc: String,
    pub youtube_handle: String,
    pub youtube_url: String,
    pub youtube_desc: String,
    pub maps_embed_url: String,
    pub maps_direct_url: String,
    pub lapor_url: String,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

impl ContactSetting {
    pub async fn current_or_seed() -> laravel::Result<Self> {
        if let Some(existing) = Self::query()
            .filter(Self::deleted_at.is_null())
            .order_by(Self::created_at.asc())
            .first()
            .await?
        {
            return Ok(existing);
        }

        create!(ContactSetting {
            hero_title: "Kontak & Media Sosial Resmi",
            hero_subtitle: "Terhubung langsung dengan BAPPERIDA Kabupaten Pringsewu melalui kantor pelayanan, surat elektronik resmi, dan jejaring media sosial interaktif kami.",
            office_address: "Kompleks Perkantoran Pemerintah Kabupaten Pringsewu\nJl. Dr. Sugiri Syarief, MPH, Pekon Way Rejo, Kec. Pagelaran, Kabupaten Pringsewu, Provinsi Lampung 35372",
            office_hours: "Senin – Kamis : 07.30 – 16.00 WIB\nJumat : 07.30 – 16.30 WIB\nSabtu, Minggu & Libur Nasional : Tutup",
            office_phone: "(0729) 7081363",
            call_center: "112",
            office_email: "bapperida@pringsewukab.go.id",
            website_url: "https://bapperida.pringsewukab.go.id",
            instagram_handle: "@bapperidapsw",
            instagram_url: "https://www.instagram.com/bapperidapsw",
            instagram_desc: "Dapatkan update info infografis perencanaan, dokumentasi agenda kedinasan, kegiatan riset, dan publikasi inovasi daerah Kabupaten Pringsewu.",
            youtube_handle: "swarabapperida",
            youtube_url: "https://www.youtube.com/@swarabapperida",
            youtube_desc: "Tonton siaran dokumentasi forum konsultasi publik RKPD/RPJMD, podcast bincang inovasi daerah, serta video edukasi pembangunan Pringsewu.",
            maps_embed_url: "https://maps.google.com/maps?q=-5.3453305,105.0045756&hl=id&z=17&output=embed",
            maps_direct_url: "https://maps.app.goo.gl/dRhFrkzwfKyPEmFA7",
            lapor_url: "https://www.lapor.go.id",
        })
        .await
    }
}
