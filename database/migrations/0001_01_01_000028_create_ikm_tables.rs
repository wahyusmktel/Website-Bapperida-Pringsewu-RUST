use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("ikm_responses", |table| {
            table.uuid("id").primary();
            table.string("respondent_name").default("Anonim");
            table.string("gender").default("L");
            table.string("age_group").default("31-40");
            table.string("education").default("S1");
            table.string("occupation").default("Masyarakat Umum");
            table.string("service_type").default("Permohonan Data & Informasi");
            table.integer("u1_persyaratan").default(4);
            table.integer("u2_prosedur").default(4);
            table.integer("u3_waktu").default(4);
            table.integer("u4_biaya").default(4);
            table.integer("u5_produk").default(4);
            table.integer("u6_kompetensi").default(4);
            table.integer("u7_perilaku").default(4);
            table.integer("u8_pengaduan").default(4);
            table.integer("u9_sarana").default(4);
            table.double("average_score").default(4.0);
            table.double("ikm_score").default(100.0);
            table.text("feedback").nullable();
            table.integer("survey_year").default(2026);
            table.boolean("is_verified").default(true);
            table.string("ip_address").nullable();
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await?;

    Ok(())
}
