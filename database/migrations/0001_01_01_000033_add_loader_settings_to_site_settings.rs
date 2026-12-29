use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("site_settings", |table| {
            table.boolean("loader_enabled").default(true);
            table.string("loader_mode").default("elephant_barbell");
            table.string("loader_logo_path").nullable();
            table.string("loader_animation").default("float");
            table.string("loader_title").default("BAPPERIDA Kabupaten Pringsewu");
            table
                .string("loader_subtitle")
                .default("Memuat Portal Perencanaan, Riset & Inovasi Daerah...");
        })
        .await?;

    Ok(())
}
