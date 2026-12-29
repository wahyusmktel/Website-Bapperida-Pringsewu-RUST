use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("national_priorities", |table| {
            table.uuid("id").primary();
            table.string("code").index();
            table.string("title");
            table.text("description");
            table.integer("realization_percent").default(0);
            table.integer("target_percent").default(100);
            table.string("status_indicator").default("positive"); // positive, stagnant, negative
            table.string("icon_key").default("chart");
            table.string("period_label").default("RPJMN 2025–2029");
            table.string("regional_alignment").nullable();
            table.integer("sort_order").default(0).index();
            table.boolean("is_active").default(true).index();
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await
}
