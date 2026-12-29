use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("news_comments", |table| {
            table.uuid("id").primary();
            table.uuid("article_id").index();
            table.uuid("parent_id").nullable().index();
            table.string("author_name").length(120);
            table.string("author_email").length(160).nullable();
            table.text("body");
            table.string("status").length(20).default("pending").index();
            table.string("ip_address").length(45).nullable();
            table.string("user_agent").length(512).nullable();
            // Standar Audit IT ISO
            table.uuid("created_by").nullable().index();
            table.uuid("updated_by").nullable().index();
            table.timestamps();
            table.soft_deletes();
        })
        .await
}
