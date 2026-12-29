use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("organization_nodes", |table| {
            table.string("rank_grade").nullable();
            table.string("role_category").nullable();
            table.string("scope_summary").nullable();
            table.text("education_json").nullable();
            table.text("experience_json").nullable();
        })
        .await?;

    Ok(())
}
