use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("client_otps", |table| {
            table.id();
            table.string("phone");
            table.string("otp_code");
            table.string("purpose").default("auth");
            table.timestamp("expires_at");
            table.timestamp("used_at").nullable();
            table.timestamps();
            table.index(["phone", "purpose"]);
        })
        .await
}
