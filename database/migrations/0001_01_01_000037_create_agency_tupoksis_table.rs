use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("agency_tupoksis", |table| {
            table.uuid("id").primary();
            table.string("hero_title");
            table.text("hero_subtitle");
            table.text("main_duty");
            table.string("legal_basis");
            table.text("official_functions_json");
            table.text("unit_duties_json");
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await?;

    Ok(())
}
