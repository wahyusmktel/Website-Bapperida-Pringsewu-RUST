use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("news_articles", |table| {
            table.boolean("allow_comments").default(true);
        })
        .await
}
