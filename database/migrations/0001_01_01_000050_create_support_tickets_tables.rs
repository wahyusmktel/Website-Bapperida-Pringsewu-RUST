use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("support_tickets", |table| {
            table.uuid("id").primary();
            table.string("ticket_code").unique();
            table.string("subject");
            table.string("category").default("Umum");
            table.string("priority").default("normal"); // normal | high | urgent
            table.string("status").default("open"); // open | in_progress | resolved | closed

            // Pengirim & Tujuan Berjenjang Antar Role
            table.uuid("sender_user_id");
            table.string("sender_name");
            table.string("sender_role");
            table.string("sender_district").nullable();
            table.string("sender_village").nullable();

            table.string("target_role"); // super_admin | admin_kecamatan | admin_pekon | pengelola_sppg
            table.string("target_district").nullable();
            table.string("target_village").nullable();
            table.uuid("target_user_id").nullable();

            // Audit IT ISO
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await?;

    tx.schema()
        .create("support_ticket_messages", |table| {
            table.uuid("id").primary();
            table.uuid("ticket_id");
            table.uuid("sender_user_id");
            table.string("sender_name");
            table.string("sender_role");
            table.text("body");

            // Audit IT ISO
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await?;

    Ok(())
}
