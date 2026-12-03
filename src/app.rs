use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};
use laravel_tenanted::WithTenancy;

use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::models::User;
use crate::routes;

pub fn configure() -> ApplicationBuilder {
    configure_with_tenant_url(None)
}

pub fn configure_with_tenant_url(tenant_url: Option<String>) -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_tenancy_using(|t| {
            if let Some(url) = tenant_url {
                t.database(url);
            }
            t.session("active_org")
                .central_connection("central")
                .auto_create(false)
                .allow_untenanted_cache()
                .cleanup_storage_disk("local")
                .create_table("projects", |table| {
                    table.id();
                    table.string("name");
                    table.string("status").default("active");
                    table.string("owner_email");
                    table.timestamps();
                });
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
