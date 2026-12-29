use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("sdgs_goals", |table| {
            table.uuid("id").primary();
            table.integer("goal_number");
            table.string("pillar");
            table.string("title");
            table.string("color_hex").default("#024425");
            table.double("target_percent").default(100.0);
            table.double("achieved_percent").default(0.0);
            table.integer("indicators_count").default(0);
            table.integer("indicators_achieved").default(0);
            table.integer("data_year").default(2025);
            table.text("summary");
            table.text("priority_programs").nullable();
            table.string("lead_opd").default("");
            table.boolean("is_priority").default(false);
            table.boolean("is_active").default(true);
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await?;

    Ok(())
}
