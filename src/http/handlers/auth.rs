use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;
use laravel::view::View;

use crate::http::handlers::chirps;
use crate::models::User;

pub async fn show_register() -> View {
    view("auth.register", ())
}

#[laravel::auth::page(login)]
pub async fn show_login() -> View {
    view("auth.login", ())
}

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(required, max_length(255))]
    name: String,
    // The original compares and stores email addresses exactly as typed, so this port does too...
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, min_length(8), confirmed)]
    password: Password,
}

pub async fn register(auth: Auth<User>, Valid(form): Valid<Register>) -> laravel::Result<Redirect> {
    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
    })
    .await?;

    auth.login(&user).await?;

    Ok(Redirect::to("/").with("success", "Welcome to Chirper!"))
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[validate(required, email)]
    email: String,
    // A `Password` field rejects more than 72 bytes. Laravel for PHP accepts and truncates them, so
    // that type would lock out people who already have a longer password...
    #[validate(required)]
    password: String,
    remember: Option<String>,
}

/// Reads a checkbox as `$request->boolean()` does.
fn checked(value: Option<&str>) -> bool {
    value.is_some_and(|value| {
        ["1", "true", "on", "yes"]
            .iter()
            .any(|truthy| value.eq_ignore_ascii_case(truthy))
    })
}

pub async fn login(auth: Auth<User>, Valid(form): Valid<Login>) -> laravel::Result<Redirect> {
    let Some(user) = auth.validate(&form.email, &Password::from(form.password)).await? else {
        invalid!(email => "The provided credentials do not match our records.");
    };

    auth.login(&user).remember(checked(form.remember.as_deref())).await?;

    Ok(Redirect::intended(chirps::index, ()).with("success", "Welcome back!"))
}

pub async fn logout(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;

    Ok(Redirect::to("/").with("success", "You have been logged out."))
}
