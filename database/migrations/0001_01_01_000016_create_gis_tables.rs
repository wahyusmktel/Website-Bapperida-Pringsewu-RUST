use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("gis_districts", |table| {
            table.uuid("id").primary();
            table.string("name").unique();
            table.integer("population").default(0);
            table.double("area_km2").default(0.0);
            table.integer("villages_count").default(0);
            table.double("poverty_rate").default(0.0);
            table.double("road_good_percent").default(0.0);
            table.double("stunting_rate").default(0.0);
            table.string("featured_potential").default("");
            table.integer("data_year").default(2025);
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await?;

    tx.schema()
        .create("gis_points", |table| {
            table.uuid("id").primary();
            table.string("name");
            table.string("category").index(); // pemerintahan, infrastruktur, ekonomi, kesehatan, wisata
            table.string("district_name").index();
            table.double("latitude");
            table.double("longitude");
            table.string("address").default("");
            table.text("description").nullable();
            table.boolean("is_active").default(true).index();
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await
}
