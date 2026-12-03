use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::session::Session;
use serde_json::json;

use crate::http::handlers::organizations::{authorize_org, default_org_for};
use crate::models::{Project, User};

#[laravel::auth::page(home)]
pub async fn show(auth: Auth<User>, session: Session) -> laravel::Result<Page> {
    let user: User = auth.user().await?.ok_or_else(|| laravel::abort(401))?;

    let active_slug = match laravel_tenanted::current() {
        Some(slug) => Some(slug),
        None => {
            if let Some(default_org) = default_org_for(&user).await? {
                session.put("active_org", &default_org.slug);
                Some(default_org.slug)
            } else {
                None
            }
        }
    };

    let Some(slug) = active_slug else {
        return Ok(inertia::render(
            "Dashboard",
            props! {
                projects => Vec::<Project>::new(),
                tenancyInfo => serde_json::Value::Null,
            },
        ));
    };

    let (org, is_member) = authorize_org(&user, &slug).await?;

    // If `ResolveTenantMiddleware` already entered this tenant, run directly; otherwise enter it
    // cleanly for this request (e.g. first visit right after login/registration).
    let (projects, connection_name) =
        if laravel_tenanted::current().as_deref() == Some(org.slug.as_str()) {
            let projects = Project::query().order_by(Project::id.desc()).get().await?;
            let conn =
                laravel_tenanted::connection_name().unwrap_or_else(|| format!("tenant_{}", org.slug));
            (projects, conn)
        } else {
            laravel_tenanted::using_tenant(&org.slug, async {
                let projects = Project::query().order_by(Project::id.desc()).get().await?;
                let conn = laravel_tenanted::connection_name().unwrap_or_default();
                Ok::<_, laravel::Error>((projects, conn))
            })
            .await?
        };

    let stats = laravel_tenanted::manager().await?.stats();

    Ok(inertia::render(
        "Dashboard",
        props! {
            projects => projects,
            tenancyInfo => json!({
                "orgSlug": org.slug,
                "orgName": org.name,
                "orgPlan": org.plan,
                "connection": connection_name,
                "dbPath": format!("storage/tenants/{}/main.sqlite3", org.slug),
                "cacheNamespace": format!("tenant:{}:*", org.slug),
                "storagePrefix": format!("tenants/{}/", org.slug),
                "poolOpen": stats.open_tenants,
                "poolMax": stats.max_open_tenants,
                "evictions": stats.total_evictions,
                "isSuperAdminView": user.is_super_admin && !is_member,
            }),
        },
    ))
}
