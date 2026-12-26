use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("admins", |table| {
            table.id();
            table.string("name");
            table.string("email").unique();
            table.string("password");
            table.string("phone").nullable();
            table.boolean("is_active").default(true);
            table.string("avatar").nullable();
            table.timestamps();
        })
        .await
}
