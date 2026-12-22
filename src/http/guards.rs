use laravel::auth::{Authenticatable, RequestGuard};
use laravel::container::singleton;
use laravel::hash::PasswordHash;
use laravel::prelude::*;

use crate::actions::auth::MASTER_REALM;
use crate::actions::auth::keys::active_signing_key;
use crate::actions::auth::roles::realm_role_names;
use crate::actions::auth::token::{issuer, verify};
use crate::models::{Realm, UserEntity};

const ADMIN_ROLE: &str = "admin";

#[derive(Clone)]
pub struct AdminPrincipal {
    pub user_id: String,
    pub username: String,
    pub roles: Vec<String>,
}

impl Authenticatable for AdminPrincipal {
    type Id = String;

    fn auth_id(&self) -> String {
        self.user_id.clone()
    }

    fn auth_password(&self) -> Option<&PasswordHash> {
        None
    }

    fn remember_token(&self) -> Option<&str> {
        None
    }
}

#[singleton]
pub struct AdminTokens;

impl RequestGuard for AdminTokens {
    type User = AdminPrincipal;

    async fn user(&self, request: &mut Request) -> laravel::Result<Option<AdminPrincipal>> {
        let Some(token) = request.bearer_token() else {
            return Err(unauthorized());
        };

        let Some(realm) = Realm::first_where(Realm::name.eq(MASTER_REALM))
            .await?
            .filter(|realm| realm.enabled)
        else {
            return Err(unauthorized());
        };

        let Some(key) = active_signing_key(&realm.id).await? else {
            return Err(unauthorized());
        };

        let Some(claims) = verify(&key, &issuer(MASTER_REALM), token) else {
            return Err(unauthorized());
        };

        let user = UserEntity::query()
            .filter(UserEntity::id.eq(claims.sub.as_str()))
            .filter(UserEntity::realm_id.eq(realm.id.as_str()))
            .first()
            .await?
            .filter(|user| user.enabled);

        if user.is_none() {
            return Err(unauthorized());
        }

        let roles = realm_role_names(&claims.sub).await?;

        if !roles.iter().any(|role| role == ADMIN_ROLE) {
            return Err(laravel::abort(403));
        }

        Ok(Some(AdminPrincipal {
            user_id: claims.sub,
            username: claims.preferred_username,
            roles,
        }))
    }
}

fn unauthorized() -> laravel::Error {
    laravel::abort(401).with_header("WWW-Authenticate", "Bearer")
}
