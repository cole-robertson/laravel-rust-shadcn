use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page};
use laravel::model::create;
use laravel::prelude::*;
use laravel::session::Session;

use crate::http::handlers::dashboard;
use crate::models::{Organization, OrganizationMembership, User};

#[laravel::input]
#[validate(anyone)]
pub struct Registration {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn create() -> Page {
    inertia::render("auth/Register", ())
}

pub async fn store(
    auth: Auth<User>,
    session: Session,
    Valid(form): Valid<Registration>,
) -> laravel::Result<Redirect> {
    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
        is_super_admin: false,
    })
    .await?;

    // Auto-provision an isolated personal workspace database for the new user.
    let slug = format!("workspace-{}", user.id);
    laravel_tenanted::create(&slug).await?;

    let org = create!(Organization {
        slug: slug.as_str(),
        name: format!("{}'s Workspace", user.name),
        plan: "starter",
    })
    .await?;

    create!(OrganizationMembership {
        user_id: user.id,
        organization_id: org.id,
        role: "owner",
    })
    .await?;

    auth.login(&user).await?;
    session.put("active_org", &org.slug);

    Ok(redirect!(dashboard::show))
}
