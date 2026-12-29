use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("agendas", |table| {
            table.uuid("id").primary();
            table.string("title");
            table.string("slug").unique();
            table.string("category").index();
            table.string("organizer");
            table.string("location");
            table.string("maps_url").nullable();
            table.text("summary");
            table.text("description");
            table.timestamp("start_at").index();
            table.timestamp("end_at").index();
            table.boolean("is_published").default(true).index();
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await
}
