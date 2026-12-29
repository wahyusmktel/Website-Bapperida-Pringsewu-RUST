use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("research_items", |table| {
            table.uuid("id").primary();
            table.string("item_type").default("hasil_penelitian");
            table.string("category").default("Tata Kelola");
            table.string("title");
            table.string("author_or_opd").default("");
            table.integer("year").default(2025);
            table.string("status_label").default("Terpublikasi");
            table.text("summary");
            table.string("image_path").nullable();
            table.string("pdf_path").nullable();
            table.integer("download_count").default(0);
            table.integer("sort_order").default(0);
            table.boolean("is_active").default(true);
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await?;

    tx.schema()
        .create("innovation_submissions", |table| {
            table.uuid("id").primary();
            table.string("applicant_name");
            table.string("applicant_type").default("masyarakat");
            table.string("institution").default("");
            table.string("email");
            table.string("phone");
            table.string("submission_type").default("inovasi_daerah");
            table.string("title");
            table.string("sector").default("Pelayanan Publik");
            table.text("summary");
            table.string("proposal_pdf_path").nullable();
            table.string("status").default("pending");
            table.text("admin_notes").nullable();
            table.string("ip_address").nullable();
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await?;

    tx.schema()
        .alter("site_settings", |table| {
            table.boolean("show_innovation_submission").default(true);
        })
        .await?;

    Ok(())
}
