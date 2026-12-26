use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("clients", |table| {
            table.id();
            table.string("name");
            table.string("phone").nullable();
            table.timestamp("phone_verified_at").nullable();
            table.string("email").nullable();
            table.string("username").nullable();
            table.string("password").nullable();
            table.string("google_id").nullable();
            table.string("facebook_id").nullable();
            table.string("avatar").nullable();
            table.string("gender").nullable();
            table.string("type").default("customer");
            table.double("balance").default(0.0);
            table.text("address").nullable();
            table.boolean("is_active").default(true);
            table.string("status").default("pending");
            table.timestamps();
            table.index(["phone"]);
            table.index(["email"]);
            table.index(["username"]);
        })
        .await
}
