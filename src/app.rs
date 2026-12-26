use laravel::foundation::ApplicationBuilder;
use laravel::{Application, model};

use crate::http::middleware::{handle_visitor_session, no_index_api_responses};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware
                .append(no_index_api_responses)
                .web(|web| {
                    web.append(handle_visitor_session);
                });
        })
}

pub fn create() -> Application {
    configure().create()
}
