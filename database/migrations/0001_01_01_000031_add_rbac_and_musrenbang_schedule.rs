use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("district_name").nullable();
            table.string("village_name").nullable();
        })
        .await?;

    tx.schema()
        .alter("site_settings", |table| {
            table.integer("musrenbang_planning_year").default(2027);
            table.string("musrenbang_open_at").nullable();
            table.string("musrenbang_close_at").nullable();
        })
        .await?;

    Ok(())
}
