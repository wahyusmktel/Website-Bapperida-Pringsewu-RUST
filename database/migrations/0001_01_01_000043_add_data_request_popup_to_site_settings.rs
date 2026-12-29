use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("site_settings", |table| {
            table.boolean("data_request_popup_enabled").default(true);
            table
                .string("data_request_popup_title")
                .default("Alur Permohonan Informasi Publik");
            table
                .string("data_request_popup_subtitle")
                .default("PPID Kabupaten Pringsewu — Hotline 0729 7330063");
            table
                .string("data_request_popup_image_path")
                .default("/images/layanan/alur-ppid-pringsewu.jpg");
            table.string("data_request_popup_link_url").nullable();
        })
        .await?;

    Ok(())
}
