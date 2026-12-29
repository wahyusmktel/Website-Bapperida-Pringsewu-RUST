use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("users", |table| {
            table.uuid("id").primary();
            table.string("name");
            table.string("email").unique();
            table.timestamp("email_verified_at").nullable();
            table.string("password");
            table.string("role").default("super_admin");
            table.boolean("is_active").default(true);
            table.integer("failed_login_attempts").default(0);
            table.timestamp("locked_until").nullable();
            table.timestamp("last_login_at").nullable();
            table.string("last_login_ip").length(45).nullable();
            table.string("last_login_user_agent").length(512).nullable();
            table.remember_token();
            // Standar Audit IT ISO
            table.uuid("created_by").nullable().index();
            table.uuid("updated_by").nullable().index();
            table.timestamps();
            table.soft_deletes();
        })
        .await
}
