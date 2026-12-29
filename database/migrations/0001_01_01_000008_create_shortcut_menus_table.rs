use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("shortcut_menus", |table| {
            table.uuid("id").primary();
            table.string("title").length(120);
            table.string("subtitle").length(200).nullable();
            table.string("icon_path").length(500);
            table.string("link_url").length(500);
            table.boolean("open_in_new_tab").default(false);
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
