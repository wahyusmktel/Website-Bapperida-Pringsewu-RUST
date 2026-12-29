use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("organization_nodes", |table| {
            table.uuid("id").primary();
            table.string("unit_code");
            table.string("level_type"); // kaban | sekretaris | sekretariat_unit | bidang
            table.string("position_title");
            table.string("full_unit_name");
            table.string("official_name");
            table.string("nip");
            table.boolean("is_functional").default(false);
            table.boolean("has_functional_group").default(false);
            table.string("photo_path").nullable();
            table.integer("sort_order").default(0);
            table.boolean("is_active").default(true);
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await?;

    Ok(())
}
