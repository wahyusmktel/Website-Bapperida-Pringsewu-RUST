use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("activity_logs", |table| {
            table.uuid("id").primary();
            table.uuid("user_id").nullable().index();
            table.string("action").length(120).index();
            table.text("description");
            table.string("ip_address").length(45).nullable();
            table.string("user_agent").length(512).nullable();
            table.json("properties").nullable();
            // Standar Audit IT ISO
            table.uuid("created_by").nullable().index();
            table.uuid("updated_by").nullable().index();
            table.timestamps();
            table.soft_deletes();
        })
        .await
}
