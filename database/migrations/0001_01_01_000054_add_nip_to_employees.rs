use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("employees", |table| {
            table.string("nip").nullable();
        })
        .await?;

    Ok(())
}
