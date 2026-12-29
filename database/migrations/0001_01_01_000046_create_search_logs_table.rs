use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("search_logs", |table| {
            table.uuid("id").primary();
            table.string("query");
            table.string("normalized_query");
            table.integer("results_count").default(0);
            table.string("search_source").default("full_page");
            table.string("ip_address").nullable();
            table.string("location_label").default("Tidak Diketahui");
            table.string("device_type").default("Desktop");
            table.string("user_agent").nullable();
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await?;

    Ok(())
}
