use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("hero_slides", |table| {
            table.uuid("id").primary();
            table.string("tag").length(160);
            table.string("title").length(255);
            table.string("highlight").length(255);
            table.text("description");
            table.string("landmark").length(160);
            table.string("landmark_subtitle").length(255).nullable();
            table.string("landmark_badge").length(120);
            table.string("image_path").length(500);
            table.string("primary_cta_label").length(100).nullable();
            table.string("primary_cta_href").length(500).nullable();
            table.string("secondary_cta_label").length(100).nullable();
            table.string("secondary_cta_href").length(500).nullable();
            table.string("quick_stat_label").length(120).nullable();
            table.string("quick_stat_value").length(40).nullable();
            table.string("quick_stat_desc").length(120).nullable();
            table.integer("sort_order").default(0).index();
            table.boolean("is_active").default(true).index();
            // Standar Audit IT ISO
            table.uuid("created_by").nullable().index();
            table.uuid("updated_by").nullable().index();
            table.timestamps();
            table.soft_deletes();
        })
        .await
}
