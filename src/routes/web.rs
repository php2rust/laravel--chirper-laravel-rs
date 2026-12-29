use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{auth, chirps};

pub fn routes(route: &mut Router) {
    route.get("/", chirps::index);

    // Protected routes
    route.middleware(Authenticate).group(|route| {
        route.post("/chirps", chirps::store);
        route.get("/chirps/{chirp}/edit", chirps::edit);
        route.put("/chirps/{chirp}", chirps::update);
        route.delete("/chirps/{chirp}", chirps::destroy);

        route.post("/logout", auth::logout);
    });

    // Registration and login routes
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/register", auth::show_register);
        route.post("/register", auth::register);

        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
    });
}
