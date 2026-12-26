use laravel::prelude::*;

use crate::http::handlers::{admin_courier, webhooks};

pub fn routes(route: &mut Router) {
    route.get("/facebook", webhooks::verify_facebook);
    route.post("/facebook", webhooks::handle_facebook);
    route.get("/whatsapp", webhooks::verify_whatsapp);
    route.post("/whatsapp", webhooks::handle_whatsapp);
    route.post("/courier/{provider}", admin_courier::courier_webhook);
}
