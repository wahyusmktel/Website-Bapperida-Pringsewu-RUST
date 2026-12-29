use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("news_categories", |table| {
            table.uuid("id").primary();
            table.string("code").length(20).unique();
            table.string("name").length(160);
            table.string("slug").length(80).unique();
            table.string("description").length(255).nullable();
            table.integer("sort_order").default(0).index();
            // Standar Audit IT ISO
            table.uuid("created_by").nullable().index();
            table.uuid("updated_by").nullable().index();
            table.timestamps();
            table.soft_deletes();
        })
        .await
}
