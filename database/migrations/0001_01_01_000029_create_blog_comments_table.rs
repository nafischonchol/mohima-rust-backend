use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("blog_comments", |table| {
            table.id();
            table.big_integer("blog_post_id");
            table.big_integer("client_id").nullable();
            table.string("author_name");
            table.text("comment");
            table.boolean("is_approved").default(true);
            table.timestamps();
            table.index(["blog_post_id", "is_approved"]);
        })
        .await
}
