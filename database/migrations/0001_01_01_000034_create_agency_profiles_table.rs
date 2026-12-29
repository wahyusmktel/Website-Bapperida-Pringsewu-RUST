use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("agency_profiles", |table| {
            table.uuid("id").primary();
            table.string("hero_badge");
            table.string("hero_title");
            table.text("hero_subtitle");
            table.string("slogan");
            table.string("motto_label");
            table.text("motto_description");
            table.string("history_label");
            table.string("history_title");
            table.text("history_body");
            table.string("official_name");
            table.string("agency_type");
            table.string("latest_regulation");
            table.string("core_focus");
            table.string("office_address");
            table.text("main_commitment");
            table.text("legal_basics_json");
            table.text("scope_points_json");
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await?;

    Ok(())
}
