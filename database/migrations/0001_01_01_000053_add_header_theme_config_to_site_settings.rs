use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("site_settings", |table| {
            table.text("header_theme_config_json").nullable();
        })
        .await?;

    Ok(())
}
