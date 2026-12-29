use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("sdgs_partnerships", |table| {
            table.uuid("id").primary();
            table.string("platform_type").default("pemerintah");
            table.string("partner_name");
            table.string("role_label").default("");
            table.string("program_focus").nullable();
            table.text("description");
            table.string("accent_color").default("#024425");
            table.string("website_url").nullable();
            table.integer("sort_order").default(0);
            table.boolean("is_active").default(true);
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await?;

    tx.schema()
        .alter("site_settings", |table| {
            table.boolean("show_sdgs_collaboration").default(true);
        })
        .await?;

    Ok(())
}
