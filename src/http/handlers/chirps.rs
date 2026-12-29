use laravel::auth::Auth;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::view::View;
use serde::Serialize;

use crate::models::{Chirp, User};
use crate::policies::ChirpPolicy;

/// A chirp as the feed shows it.
#[derive(Serialize)]
struct FeedItem {
    #[serde(flatten)]
    chirp: Chirp,
    edited: bool,
}

pub async fn index(auth: Auth<User>) -> laravel::Result<View> {
    let chirps: Vec<FeedItem> = Chirp::query()
        .with(Chirp::user)
        .latest(Chirp::created_at)
        .limit(50)
        .get()
        .await?
        .into_iter()
        .map(|chirp| FeedItem {
            edited: chirp.updated_at > chirp.created_at.plus(5.seconds()),
            chirp,
        })
        .collect();

    Ok(view("home", data! { chirps, user => auth.user().await? }))
}

#[laravel::input(fills = Chirp)]
#[validate(authenticated)]
pub struct StoreChirp {
    #[validate(
        required.message("Please write something to chirp!"),
        max_length(255).message("Chirps must be 255 characters or less.")
    )]
    message: String,
}

pub async fn store(user: Authenticated<User>, Valid(form): Valid<StoreChirp>) -> laravel::Result<Redirect> {
    create!(user.chirps() { ..form }).await?;

    Ok(Redirect::to("/").with("success", "Your chirp has been posted!"))
}

pub async fn edit(user: Authenticated<User>, chirp: Chirp) -> laravel::Result<View> {
    user.authorize(ChirpPolicy::update, &chirp).await?;

    Ok(view("chirps.edit", data! { chirp, user => &*user }))
}

#[laravel::input(fills = Chirp)]
#[validate(authorize(ChirpPolicy::update, route("chirp")))]
pub struct UpdateChirp {
    #[validate(required, max_length(255))]
    message: String,
}

pub async fn update(mut chirp: Chirp, Valid(form): Valid<UpdateChirp>) -> laravel::Result<Redirect> {
    update!(chirp { ..form }).await?;

    Ok(Redirect::to("/").with("success", "Chirp updated!"))
}

pub async fn destroy(user: Authenticated<User>, chirp: Chirp) -> laravel::Result<Redirect> {
    user.authorize(ChirpPolicy::delete, &chirp).await?;

    chirp.delete().await?;

    Ok(Redirect::to("/").with("success", "Chirp deleted!"))
}
