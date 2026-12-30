use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("avatar_path").nullable();
            table.string("cover_path").nullable();
            table.string("phone").nullable();
            table.string("position_title").nullable();
            table.text("bio").nullable();
        })
        .await?;

    Ok(())
}
