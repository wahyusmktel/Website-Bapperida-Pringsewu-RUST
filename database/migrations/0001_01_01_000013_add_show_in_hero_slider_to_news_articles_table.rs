use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("news_articles", |table| {
            table.boolean("show_in_hero_slider").default(false);
        })
        .await
}
