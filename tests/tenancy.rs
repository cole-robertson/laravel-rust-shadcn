use app::models::{Organization, OrganizationMembership, Project, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn org_switcher_isolates_tenant_databases_and_enforces_super_admin(
    app: Application,
) -> laravel::Result<()> {
    let admin = create!(User::factory().super_admin() {
        name: "Admin",
        email: "admin@example.com",
        password: "password",
    })
    .await?;

    let alice = create!(User::factory() {
        name: "Alice",
        email: "alice@acme.test",
        password: "password",
    })
    .await?;

    laravel_tenanted::create("acme").await?;
    laravel_tenanted::create("globex").await?;

    let acme = create!(Organization {
        slug: "acme",
        name: "Acme Corp",
        plan: "enterprise",
    })
    .await?;
    let _globex = create!(Organization {
        slug: "globex",
        name: "Globex Labs",
        plan: "pro",
    })
    .await?;

    create!(OrganizationMembership {
        user_id: admin.id,
        organization_id: acme.id,
        role: "owner",
    })
    .await?;
    create!(OrganizationMembership {
        user_id: alice.id,
        organization_id: acme.id,
        role: "owner",
    })
    .await?;

    laravel_tenanted::using_tenant("acme", async {
        create!(Project {
            name: "Acme Secret Project",
            status: "active",
            owner_email: "alice@acme.test",
        })
        .await?;
        Ok::<_, laravel::Error>(())
    })
    .await?;

    laravel_tenanted::using_tenant("globex", async {
        create!(Project {
            name: "Globex Confidential",
            status: "active",
            owner_email: "bob@globex.test",
        })
        .await?;
        Ok::<_, laravel::Error>(())
    })
    .await?;

    // Regular member Alice sees Acme's project on dashboard and CANNOT switch into Globex (403).
    app.get("/dashboard")
        .acting_as(&alice)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .equals("tenancyInfo.orgSlug", "acme")
        .equals("projects.0.name", "Acme Secret Project");

    app.post("/organizations/switch")
        .acting_as(&alice)
        .form([("slug", "globex")])
        .await
        .assert_forbidden();

    // Super Admin CAN switch into Globex even without membership and sees Globex's isolated DB.
    app.post("/organizations/switch")
        .acting_as(&admin)
        .form([("slug", "globex")])
        .await
        .assert_redirect_to("/dashboard");

    app.get("/dashboard")
        .acting_as(&admin)
        .with_session(json!({ "active_org": "globex" }))
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .equals("tenancyInfo.orgSlug", "globex")
        .equals("tenancyInfo.isSuperAdminView", true)
        .equals("projects.0.name", "Globex Confidential");

    Ok(())
}
