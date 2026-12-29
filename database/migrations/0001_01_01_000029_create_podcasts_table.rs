use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("podcasts", |table| {
            table.uuid("id").primary();
            table.string("media_type").default("audio");
            table.integer("episode_number").default(1);
            table.string("title");
            table.string("host_or_guest").default("");
            table.string("category").default("Perencanaan");
            table.string("duration_label").default("15:00");
            table.text("description");
            table.string("cover_image").nullable();
            table.string("audio_path").nullable();
            table.string("youtube_url").nullable();
            table.string("published_date").default("2026-03-01");
            table.integer("play_count").default(0);
            table.boolean("is_featured").default(false);
            table.boolean("is_active").default(true);
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await?;

    Ok(())
}
