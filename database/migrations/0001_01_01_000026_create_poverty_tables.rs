use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("poverty_trends", |table| {
            table.uuid("id").primary();
            table.integer("year");
            table.double("poverty_rate").default(0.0);
            table.double("poor_population_thousands").default(0.0);
            table.integer("poverty_line_idr").default(500000);
            table.double("depth_index_p1").default(0.0);
            table.double("severity_index_p2").default(0.0);
            table.double("target_rate").default(8.5);
            table.string("notes").nullable();
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await?;

    tx.schema()
        .create("poverty_programs", |table| {
            table.uuid("id").primary();
            table.string("pillar").default("perlindungan_sosial");
            table.string("title");
            table.string("accent_color").default("#024425");
            table.string("target_group").default("");
            table.double("progress_percent").default(0.0);
            table.string("lead_opd").default("");
            table.text("summary");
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
