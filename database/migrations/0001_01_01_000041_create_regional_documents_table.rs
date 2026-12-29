use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("regional_documents", |table| {
            table.uuid("id").primary();
            table.string("category_slug"); // perencanaan | kajian | analisis | laporan-*
            table.string("doc_type"); // RKPD | RPJMD | RPJPD | Renstra | Renja | P-RKPD | Kajian | Analisis
            table.string("title");
            table.string("slug").unique();
            table.integer("year");
            table.string("document_number");
            table.text("description");
            table.string("file_path").nullable();
            table.string("file_size_label");
            table.integer("downloads_count").default(0);
            table.boolean("is_published").default(true);
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await?;

    Ok(())
}
