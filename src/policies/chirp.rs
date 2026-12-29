use laravel::auth::{Access, policy};

use crate::models::{Chirp, User};

pub struct ChirpPolicy;

#[policy]
impl ChirpPolicy {
    pub fn update(user: &User, chirp: &Chirp) -> Access {
        Self::owns(user, chirp)
    }

    pub fn delete(user: &User, chirp: &Chirp) -> Access {
        Self::owns(user, chirp)
    }
}

impl ChirpPolicy {
    fn owns(user: &User, chirp: &Chirp) -> Access {
        if user.id == chirp.user_id {
            Access::allow()
        } else {
            Access::deny("Unauthorized")
        }
    }
}
