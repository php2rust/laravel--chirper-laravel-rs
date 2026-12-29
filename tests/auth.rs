use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn visitors_can_register(app: Application) {
    app.post("/register")
        .form([
            ("name", "Ann"),
            ("email", "ann@example.com"),
            ("password", "password1"),
            ("password_confirmation", "password1"),
        ])
        .await
        .assert_redirect_to("/")
        .assert_authenticated();
}

#[laravel::test]
async fn a_wrong_password_shows_the_original_message(app: Application) {
    app.post("/login")
        .from("/login")
        .form([("email", "ann@example.com"), ("password", "wrong")])
        .follow_redirects()
        .await
        .assert_see("The provided credentials do not match our records.");
}

#[laravel::test]
async fn long_passwords_that_php_truncated_still_work(app: Application) -> laravel::Result<()> {
    // PHP hashed 80 characters, and bcrypt used only the first 72...
    let user = create!(User {
        name: "Ann",
        email: "ann@example.com",
        password: "L".repeat(72)
    })
    .await?;

    app.post("/login")
        .form([("email", "ann@example.com".to_owned()), ("password", "L".repeat(80))])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&user);

    Ok(())
}
