use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("musrenbang_proposals", |table| {
            table.string("proposal_pdf_path").nullable();
            table.double("latitude").nullable();
            table.double("longitude").nullable();
        })
        .await?;

    Ok(())
}
