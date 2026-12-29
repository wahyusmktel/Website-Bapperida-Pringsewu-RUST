use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("vision_missions", |table| {
            table.uuid("id").primary();
            table.string("period_label");
            table.string("hero_title");
            table.text("hero_subtitle");
            table.string("vision_headline");
            table.string("vision_acronym");
            table.text("vision_description");
            table.text("vision_pillars_json");
            table.string("mission_title");
            table.string("mission_period");
            table.text("mission_intro");
            table.text("missions_json");
            table.string("cta_title");
            table.text("cta_description");
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await?;

    Ok(())
}
