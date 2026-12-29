use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("musrenbang_proposals", |table| {
            table.uuid("id").primary();
            table.string("ticket_code");
            table.integer("planning_year").default(2027);
            table.string("stage_level").default("pekon");
            table.string("district_name");
            table.string("village_name").default("");
            table.string("sector").default("Infrastruktur & Jalan");
            table.string("title");
            table.string("location_detail").default("");
            table.string("volume_unit").default("");
            table.big_integer("estimated_budget").default(0);
            table.text("description");
            table.string("proposer_name");
            table.string("proposer_role").default("Warga / Delegasi Pekon");
            table.string("proposer_phone").default("");
            table.string("photo_path").nullable();
            table.string("target_opd").default("");
            table.string("status").default("diajukan");
            table.text("verifier_notes").nullable();
            table.string("ip_address").nullable();
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await?;

    tx.schema()
        .alter("site_settings", |table| {
            table.boolean("show_musrenbang_submission").default(true);
        })
        .await?;

    Ok(())
}
