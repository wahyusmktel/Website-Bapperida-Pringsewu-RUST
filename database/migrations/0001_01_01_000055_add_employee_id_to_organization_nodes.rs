use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("organization_nodes", |table| {
            table.uuid("employee_id").nullable();
            table.index(["employee_id"]);
        })
        .await?;

    Ok(())
}
