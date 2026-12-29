use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("site_settings", |table| {
            table.uuid("id").primary();
            table.boolean("show_topbar").default(true);
            table.boolean("show_datetime").default(true);
            table.boolean("show_language_switcher").default(true);
            table.string("topbar_bg_color").length(16).default("#024425");
            table.string("tiktok_url").length(500).nullable();
            table.boolean("show_tiktok").default(true);
            table.string("instagram_url").length(500).nullable();
            table.boolean("show_instagram").default(true);
            table.string("facebook_url").length(500).nullable();
            table.boolean("show_facebook").default(true);
            table.string("youtube_url").length(500).nullable();
            table.boolean("show_youtube").default(true);
            table.string("office_phone").length(64).nullable();
            table.string("office_email").length(160).nullable();
            // Standar Audit IT ISO
            table.uuid("created_by").nullable().index();
            table.uuid("updated_by").nullable().index();
            table.timestamps();
            table.soft_deletes();
        })
        .await
}
