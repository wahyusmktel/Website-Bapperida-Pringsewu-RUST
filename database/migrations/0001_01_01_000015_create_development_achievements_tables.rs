use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("development_achievements", |table| {
            table.uuid("id").primary();
            table.string("section").index(); // makro, infrastruktur, sosial, ekonomi, lingkungan
            table.string("code").index();
            table.string("title");
            table.string("value_display");
            table.double("numeric_value").default(0.0);
            table.string("unit").default("");
            table.string("delta_label").nullable();
            table.string("target_label").nullable();
            table.integer("progress_percent").default(0);
            table.string("status_tone").default("positive"); // positive, warning, neutral
            table.integer("year").default(2025).index();
            table.text("notes").nullable();
            table.integer("sort_order").default(0).index();
            table.boolean("is_active").default(true).index();
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await?;

    tx.schema()
        .create("development_trends", |table| {
            table.uuid("id").primary();
            table.string("indicator_code").index(); // LPE, IPM, KEMISKINAN, TPT
            table.string("indicator_name");
            table.string("unit").default("%");
            table.integer("year").index();
            table.double("realization").default(0.0);
            table.double("target").default(0.0);
            table.integer("sort_order").default(0);
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await
}
