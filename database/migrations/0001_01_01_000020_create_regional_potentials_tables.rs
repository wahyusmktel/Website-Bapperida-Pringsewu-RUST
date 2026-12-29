use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("regional_potentials", |table| {
            table.uuid("id").primary();
            table.string("sector").index(); // pertanian, perikanan, umkm, pariwisata
            table.string("title");
            table.string("district_name").index();
            table.text("summary");
            table.text("details");
            table.string("metric_label").nullable();
            table.string("metric_value").nullable();
            table.string("investment_opportunity").nullable();
            table.string("image_path").nullable();
            table.double("latitude").nullable();
            table.double("longitude").nullable();
            table.integer("sort_order").default(0).index();
            table.boolean("is_active").default(true).index();
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await?;

    tx.schema()
        .create("potential_media", |table| {
            table.uuid("id").primary();
            table.string("media_type").index(); // video | photo
            table.string("sector").default("umum");
            table.string("title");
            table.string("caption").nullable();
            table.string("youtube_url").nullable();
            table.string("image_path").nullable();
            table.integer("sort_order").default(0).index();
            table.boolean("is_active").default(true).index();
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await
}
