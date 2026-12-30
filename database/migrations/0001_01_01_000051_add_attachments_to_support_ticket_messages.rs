use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("support_ticket_messages", |table| {
            table.string("attachment_path").nullable();
            table.string("attachment_name").nullable();
        })
        .await?;

    Ok(())
}
