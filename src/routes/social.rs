use laravel::prelude::*;

use crate::http::handlers::social;

pub fn routes(route: &mut Router) {
    route.get("/tiktok/callback", social::tiktok_callback);
    route.get("/youtube/callback", social::youtube_callback);
}
