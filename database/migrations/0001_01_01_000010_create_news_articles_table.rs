use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("news_articles", |table| {
            table.uuid("id").primary();
            table.uuid("category_id").index();
            table.string("title").length(255);
            table.string("slug").length(255).unique();
            table.text("excerpt");
            table.long_text("content");
            table.string("featured_image").length(500).nullable();
            table.string("meta_description").length(320).nullable();
            table.integer("views_count").default(0);
            table.boolean("is_published").default(true).index();
            table.boolean("is_featured").default(false).index();
            table.timestamp("published_at").nullable().index();
            // Standar Audit IT ISO
            table.uuid("created_by").nullable().index();
            table.uuid("updated_by").nullable().index();
            table.timestamps();
            table.soft_deletes();
        })
        .await
}
