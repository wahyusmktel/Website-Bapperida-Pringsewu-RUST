use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("stunting_trends", |table| {
            table.uuid("id").primary();
            table.integer("year");
            table.double("ssgi_rate").default(0.0);
            table.double("eppgbm_rate").default(0.0);
            table.double("target_rate").default(14.0);
            table.integer("lokus_villages_count").default(10);
            table.string("notes").nullable();
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await?;

    tx.schema()
        .create("stunting_actions", |table| {
            table.uuid("id").primary();
            table.string("category").default("aksi_konvergensi");
            table.integer("step_number").default(1);
            table.string("title");
            table.string("district_name").nullable();
            table.string("target_label").nullable();
            table.double("progress_percent").default(0.0);
            table.string("lead_opd").default("");
            table.text("description");
            table.boolean("is_active").default(true);
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await?;

    Ok(())
}
