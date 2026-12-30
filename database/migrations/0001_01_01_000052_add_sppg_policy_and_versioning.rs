use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("site_settings", |table| {
            table.boolean("sppg_allow_kecamatan_edit").default(false);
        })
        .await?;

    tx.schema()
        .alter("sppg_audits", |table| {
            table.integer("audit_version").default(1);
            table.boolean("is_latest").default(true);
        })
        .await?;

    Ok(())
}
