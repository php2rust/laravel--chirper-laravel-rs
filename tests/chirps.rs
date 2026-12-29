use app::models::{Chirp, User};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn user(name: &str) -> laravel::Result<User> {
    let email = format!("{}@example.com", name.to_lowercase());

    create!(User {
        name,
        email,
        password: "password1"
    })
    .await
}

async fn chirp(user: &User, message: &str) -> laravel::Result<Chirp> {
    create!(user.chirps() { message }).await
}

#[laravel::test]
async fn anyone_can_read_the_feed(app: Application) -> laravel::Result<()> {
    let ann = user("Ann").await?;
    chirp(&ann, "<script>alert(1)</script>").await?;

    app.get("/")
        .await
        .assert_ok()
        .assert_see("Ann")
        .assert_dont_see_html("<script>alert(1)</script>")
        .assert_dont_see("Delete");

    Ok(())
}

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) {
    app.post("/chirps")
        .form([("message", "Hello")])
        .await
        .assert_redirect_to("/login");
}

#[laravel::test]
async fn users_can_post_a_chirp(app: Application) -> laravel::Result<()> {
    let ann = user("Ann").await?;

    app.post("/chirps")
        .acting_as(&ann)
        .form([("message", "Hello")])
        .follow_redirects()
        .await
        .assert_see("Your chirp has been posted!")
        .assert_see("Hello");

    app.post("/chirps")
        .acting_as(&ann)
        .from("/")
        .form([("message", "x".repeat(256))])
        .follow_redirects()
        .await
        .assert_see("Chirps must be 255 characters or less.");

    Ok(())
}

#[laravel::test]
async fn only_the_author_can_change_a_chirp(app: Application) -> laravel::Result<()> {
    let (ann, bob) = (user("Ann").await?, user("Bob").await?);
    let chirp = chirp(&ann, "Original").await?;
    let path = format!("/chirps/{}", chirp.id);

    app.get(format!("{path}/edit")).acting_as(&bob).await.assert_status(403);
    // The owner check comes before validation...
    app.put(&path)
        .acting_as(&bob)
        .form([("message", "")])
        .await
        .assert_status(403);
    app.delete(&path).acting_as(&bob).await.assert_status(403);

    app.put(&path)
        .acting_as(&ann)
        .form([("message", "Edited")])
        .await
        .assert_redirect_to("/")
        .assert_session_has("success", "Chirp updated!");
    assert_eq!(Chirp::find_or_fail(chirp.id).await?.message, "Edited");

    app.delete(&path).acting_as(&ann).await.assert_redirect_to("/");
    assert!(Chirp::find(chirp.id).await?.is_none());

    Ok(())
}
