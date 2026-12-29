use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("spm_sectors", |table| {
            table.uuid("id").primary();
            table.string("sector_code").default("pendidikan");
            table.string("title");
            table.string("accent_color").default("#024425");
            table.double("achieved_percent").default(0.0);
            table.double("target_percent").default(100.0);
            table.double("mutu_percent").default(0.0);
            table.double("penerima_percent").default(0.0);
            table.integer("data_year").default(2025);
            table.string("lead_opd").default("");
            table.text("summary");
            table.text("service_types").nullable();
            table.integer("sort_order").default(0);
            table.boolean("is_active").default(true);
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await?;

    tx.schema()
        .create("spm_trends", |table| {
            table.uuid("id").primary();
            table.integer("year");
            table.double("average_index").default(0.0);
            table.double("target_index").default(95.0);
            table.string("category_label").default("Tuntas Madya");
            table.string("notes").nullable();
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await?;

    Ok(())
}
