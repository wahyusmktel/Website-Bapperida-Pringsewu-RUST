use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("spm_media", |table| {
            table.uuid("id").primary();
            table.string("media_type").default("photo");
            table.string("sector_code").default("umum");
            table.string("title");
            table.string("caption").nullable();
            table.string("youtube_url").nullable();
            table.string("image_path").nullable();
            table.integer("sort_order").default(0);
            table.boolean("is_active").default(true);
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await?;

    Ok(())
}
