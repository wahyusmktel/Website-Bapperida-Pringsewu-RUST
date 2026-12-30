use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::models::{ContactSetting, RunningText, SiteSetting, User};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user = request.user::<User>().await?;
        let status = request
            .session()
            .ok()
            .and_then(|session| session.get::<String>("status"));

        let site_settings = SiteSetting::query()
            .filter(SiteSetting::deleted_at.is_null())
            .order_by(SiteSetting::created_at.asc())
            .first()
            .await
            .ok()
            .flatten();

        let contact_setting = ContactSetting::query()
            .filter(ContactSetting::deleted_at.is_null())
            .order_by(ContactSetting::created_at.asc())
            .first()
            .await
            .ok()
            .flatten();

        let footer_config = crate::http::handlers::admin_footer::load_footer_config(
            site_settings.as_ref(),
            contact_setting.as_ref(),
        );

        let header_theme =
            crate::http::handlers::admin_header_theme::resolve_active_header_theme(
                site_settings.as_ref(),
            );

        let site_seo = crate::http::handlers::admin_seo::load_seo_config(site_settings.as_ref());

        let running_texts = RunningText::query()
            .filter(RunningText::deleted_at.is_null() & RunningText::is_active.eq(true))
            .order_by(RunningText::sort_order.asc())
            .order_by(RunningText::created_at.desc())
            .get()
            .await
            .unwrap_or_default();

        Ok(props! {
            name => laravel::config().app.name.clone(),
            auth => props! { user },
            siteSettings => site_settings,
            footerConfig => footer_config,
            headerTheme => header_theme,
            siteSeo => site_seo,
            runningTexts => running_texts,
            status,
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
