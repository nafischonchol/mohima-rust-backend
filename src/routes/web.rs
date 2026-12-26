use laravel::prelude::*;

use crate::http::handlers::welcome;
use crate::http::responses::response_not_found;
use crate::routes::{admin, customer, social, webhooks};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.prefix("/customer").group(|r| {
        customer::public_routes(r);
        r.prefix("/me").group(customer::me_routes);
    });
    route.prefix("/admin").group(admin::routes);
    route.prefix("/webhooks").group(webhooks::routes);
    route.prefix("/social").group(social::routes);

    route.fallback(async || response_not_found());
}
