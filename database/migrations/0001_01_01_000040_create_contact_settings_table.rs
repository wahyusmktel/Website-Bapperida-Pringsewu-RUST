use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("contact_settings", |table| {
            table.uuid("id").primary();
            table.string("hero_title");
            table.text("hero_subtitle");
            table.text("office_address");
            table.text("office_hours");
            table.string("office_phone");
            table.string("call_center");
            table.string("office_email");
            table.string("website_url");
            table.string("instagram_handle");
            table.string("instagram_url");
            table.text("instagram_desc");
            table.string("youtube_handle");
            table.string("youtube_url");
            table.text("youtube_desc");
            table.string("maps_embed_url");
            table.string("maps_direct_url");
            table.string("lapor_url");
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await?;

    Ok(())
}
