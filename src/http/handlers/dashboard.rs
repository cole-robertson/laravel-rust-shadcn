use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::session::Session;
use laravel_tenanted::Tenant;
use serde_json::json;

use crate::http::handlers::organizations::{authorize_org, default_org_for};
use crate::models::{Project, User};

/// Entry route (`/dashboard`): redirects to the user's active or default organization URL
/// (`/orgs/{slug}/dashboard`), or renders the empty onboarding dashboard if the user has no orgs.
#[laravel::auth::page(home)]
pub async fn show(auth: Auth<User>, session: Session) -> laravel::Result<Response> {
    let user: User = auth.user().await?.ok_or_else(|| laravel::abort(401))?;

    if let Some(saved) = session.get::<String>("active_org")
        && let Ok((org, _)) = authorize_org(&user, &saved).await
    {
        return Ok(Redirect::to(format!("/orgs/{}/dashboard", org.slug)).into_response());
    }

    if let Some(default_org) = default_org_for(&user).await? {
        session.put("active_org", &default_org.slug);
        return Ok(Redirect::to(format!("/orgs/{}/dashboard", default_org.slug)).into_response());
    }

    Ok(inertia::render(
        "Dashboard",
        props! {
            projects => Vec::<Project>::new(),
            tenancyInfo => serde_json::Value::Null,
        },
    )
    .into_response())
}

/// Organization-scoped dashboard (`/orgs/{org}/dashboard`): tenant database is resolved directly
/// from the URL path by `ResolveTenantMiddleware` so multiple tabs stay independently isolated!
pub async fn show_org(
    auth: Auth<User>,
    session: Session,
    tenant: Tenant,
    headers: laravel::axum::http::HeaderMap,
) -> laravel::Result<Page> {
    let user: User = auth.user().await?.ok_or_else(|| laravel::abort(401))?;
    let (org, is_member) = authorize_org(&user, tenant.as_str()).await?;

    let is_prefetch = headers
        .get("purpose")
        .or_else(|| headers.get("sec-purpose"))
        .and_then(|v| v.to_str().ok())
        .map(|v| v.to_ascii_lowercase().contains("prefetch"))
        .unwrap_or(false);

    // Remember as default for future `/dashboard` visits (never overrides another tab's URL,
    // and never mutates session state during speculative Inertia hover prefetches!).
    if !is_prefetch && session.get::<String>("active_org").as_deref() != Some(org.slug.as_str()) {
        session.put("active_org", &org.slug);
    }

    let projects = Project::query().order_by(Project::id.desc()).get().await?;
    let connection_name =
        laravel_tenanted::connection_name().unwrap_or_else(|| format!("tenant_{}", org.slug));
    let stats = laravel_tenanted::manager().await?.stats();
    let durable = crate::app::litebucket_active();
    let bucket = crate::app::bucket_label();
    let expected_prefix = format!("tenants/{}/main", org.slug);
    let lb_stats = laravel_litebucket::all_open_dbs_stats()
        .into_iter()
        .find(|s| s.prefix == expected_prefix);

    let db_path = if durable {
        format!("r2://{bucket}/{expected_prefix}")
    } else {
        format!("storage/tenants/{}/main.sqlite3", org.slug)
    };

    Ok(inertia::render(
        "Dashboard",
        props! {
            projects => projects,
            tenancyInfo => json!({
                "orgSlug": org.slug,
                "orgName": org.name,
                "orgPlan": org.plan,
                "connection": connection_name,
                "dbPath": db_path,
                "cacheNamespace": format!("tenant:{}:*", org.slug),
                "storagePrefix": format!("tenants/{}/", org.slug),
                "poolOpen": stats.open_tenants,
                "poolMax": stats.max_open_tenants,
                "evictions": stats.total_evictions,
                "isSuperAdminView": user.is_super_admin && !is_member,
                "litebucket": if durable {
                    json!({
                        "durable": true,
                        "bucket": bucket,
                        "bootId": crate::app::boot_id(),
                        "txid": lb_stats.as_ref().map(|s| s.current_txid).unwrap_or(0),
                        "commitPages": lb_stats.as_ref().map(|s| s.commit_pages).unwrap_or(0),
                        "encrypted": std::env::var("LITEBUCKET_ENCRYPTION_KEY")
                            .map(|v| !v.trim().is_empty())
                            .unwrap_or(false),
                        "s3Gets": lb_stats.as_ref().map(|s| s.s3.get_requests).unwrap_or(0),
                        "s3Puts": lb_stats.as_ref().map(|s| s.s3.put_requests).unwrap_or(0),
                    })
                } else {
                    serde_json::Value::Null
                },
            }),
        },
    ))
}
