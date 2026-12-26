use laravel::db::col;
use laravel::queue::job;
use serde::{Deserialize, Serialize};

use crate::models::Wishlist;

/// Background job matching PHP `App\Jobs\MergeWishlistJob`.
#[derive(Debug, Clone, Serialize, Deserialize, laravel::queue::Queueable)]
pub struct MergeWishlistJob {
    pub client_id: u64,
    pub guest_token: String,
}

#[job]
impl MergeWishlistJob {
    pub async fn handle(self) -> laravel::Result<()> {
        if self.guest_token.trim().is_empty() {
            return Ok(());
        }

        let guest_rows = Wishlist::query()
            .filter(col("guest_token").eq(self.guest_token.as_str()))
            .get()
            .await?;

        for mut row in guest_rows {
            let exists = Wishlist::query()
                .filter(col("client_id").eq(self.client_id))
                .filter(col("product_id").eq(row.product_id))
                .first()
                .await?
                .is_some();

            if exists {
                Wishlist::delete(row).await?;
            } else {
                Wishlist::update(&mut row)
                    .client_id(Some(self.client_id))
                    .guest_token(None::<String>)
                    .await?;
            }
        }

        Ok(())
    }
}
