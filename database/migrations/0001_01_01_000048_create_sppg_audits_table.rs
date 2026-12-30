use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("sppg_audits", |table| {
            table.uuid("id").primary();
            table.string("inspection_number").nullable();
            table.string("inspection_date");
            table.string("sppg_id_code");
            table.string("sppg_name");
            table.string("sppg_type").default("BGN");
            table.string("district_name");
            table.string("village_name").nullable();
            table.string("address").nullable();
            table.double("latitude").nullable();
            table.double("longitude").nullable();
            table.uuid("owner_user_id").nullable();
            table.string("inspector_name");
            table.integer("beneficiary_count").default(0);
            table.string("assessment_mode").default("self_assessment");

            // 14 Indikator Resmi BGN tersimpan terstruktur (JSON)
            table.text("indicators_json");

            // Akumulasi Skor 3 Pilar & Total (100%)
            table.double("score_legalitas_sdm").default(0.0);
            table.double("score_keamanan_pangan").default(0.0);
            table.double("score_lahan_keselamatan").default(0.0);
            table.double("total_score").default(0.0);
            table.string("grade").default("Grade D");
            table.string("recommendation").default("tidak_layak");
            table.text("recommendation_reason").nullable();

            // Validasi Bertingkat: self_assessment_submitted -> kecamatan_verified -> published
            table.string("workflow_status").default("self_assessment_submitted");
            table.string("kecamatan_verifier_name").nullable();
            table.string("kecamatan_verified_at").nullable();
            table.text("kecamatan_notes").nullable();
            table.string("kabupaten_verifier_name").nullable();
            table.string("kabupaten_verified_at").nullable();
            table.text("kabupaten_notes").nullable();
            table.string("satgas_leader_name").nullable();

            // Audit IT ISO
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await?;

    Ok(())
}
