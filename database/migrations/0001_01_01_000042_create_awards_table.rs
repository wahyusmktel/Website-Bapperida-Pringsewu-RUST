use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("awards", |table| {
            table.uuid("id").primary();
            table.string("name");
            table.string("slug").unique();
            table.integer("year");
            table.string("award_date");
            table.string("category");
            table.string("organizer");
            table.string("location").nullable();
            table.text("description");
            table.string("image_path").nullable();
            table.integer("sort_order").default(0);
            table.boolean("is_published").default(true);
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await?;

    Ok(())
}
