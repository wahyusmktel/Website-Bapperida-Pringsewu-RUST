use laravel::model::{create, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model]
pub struct SiteSetting {
    pub id: Uuid,
    #[default]
    pub show_topbar: bool,
    #[default]
    pub show_datetime: bool,
    #[default]
    pub show_language_switcher: bool,
    #[default]
    pub topbar_bg_color: String,
    pub tiktok_url: Option<String>,
    #[default]
    pub show_tiktok: bool,
    pub instagram_url: Option<String>,
    #[default]
    pub show_instagram: bool,
    pub facebook_url: Option<String>,
    #[default]
    pub show_facebook: bool,
    pub youtube_url: Option<String>,
    #[default]
    pub show_youtube: bool,
    pub office_phone: Option<String>,
    pub office_email: Option<String>,
    #[default]
    pub show_sdgs_collaboration: bool,
    #[default]
    pub show_innovation_submission: bool,
    #[default]
    pub show_musrenbang_submission: bool,
    #[default]
    pub musrenbang_planning_year: i32,
    pub musrenbang_open_at: Option<String>,
    pub musrenbang_close_at: Option<String>,
    #[default]
    pub loader_enabled: bool,
    #[default]
    pub loader_mode: String,
    pub loader_logo_path: Option<String>,
    #[default]
    pub loader_animation: String,
    #[default]
    pub loader_title: String,
    #[default]
    pub loader_subtitle: String,
    #[default]
    pub data_request_popup_enabled: bool,
    #[default]
    pub data_request_popup_title: String,
    #[default]
    pub data_request_popup_subtitle: String,
    #[default]
    pub data_request_popup_image_path: String,
    pub data_request_popup_link_url: Option<String>,
    pub service_page_config_json: Option<String>,
    pub footer_config_json: Option<String>,
    pub home_stats_config_json: Option<String>,
    pub header_theme_config_json: Option<String>,
    pub seo_config_json: Option<String>,
    #[default]
    pub sppg_allow_kecamatan_edit: bool,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

impl SiteSetting {
    pub async fn current_or_seed() -> laravel::Result<Self> {
        if let Some(existing) = Self::query()
            .filter(Self::deleted_at.is_null())
            .order_by(Self::created_at.asc())
            .first()
            .await?
        {
            return Ok(existing);
        }

        create!(SiteSetting {
            show_topbar: true,
            show_datetime: true,
            show_language_switcher: true,
            topbar_bg_color: "#024425",
            tiktok_url: Some("https://www.tiktok.com/@bapperidapsw".to_owned()),
            show_tiktok: true,
            instagram_url: Some("https://www.instagram.com/bapperidapsw".to_owned()),
            show_instagram: true,
            facebook_url: Some("https://www.facebook.com/".to_owned()),
            show_facebook: true,
            youtube_url: Some("https://www.youtube.com/@swarabapperida".to_owned()),
            show_youtube: true,
            office_phone: Some("0729 - 7081363".to_owned()),
            office_email: Some("bapperida@pringsewukab.go.id".to_owned()),
        })
        .await
    }
}
