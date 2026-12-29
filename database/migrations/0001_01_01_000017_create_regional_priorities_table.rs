use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("regional_priorities", |table| {
            table.uuid("id").primary();
            table.string("kind").index(); // program | strategi
            table.string("code").index();
            table.string("title");
            table.text("summary");
            table.text("details");
            table.string("icon_key").default("building");
            table.string("period_label").default("RPJMD 2025–2029");
            table.string("target_outcome").nullable();
            table.string("lead_opd").nullable();
            table.integer("progress_percent").default(0);
            table.integer("sort_order").default(0).index();
            table.boolean("is_active").default(true).index();
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await
}
