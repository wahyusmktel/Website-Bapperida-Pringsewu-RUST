use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("employees", |table| {
            table.uuid("id").primary();
            table.integer("sort_order").default(0);
            table.string("name");
            table.string("rank_grade");
            table.string("position");
            table.string("category"); // Struktural | Fungsional | Pelaksana/PPPK
            table.boolean("is_active").default(true);
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await?;

    Ok(())
}
