use laravel::prelude::*;
use serde_json::json;

use crate::actions::auth::keys::active_signing_key;
use crate::actions::auth::password::check_password;
use crate::actions::auth::roles::realm_role_names;
use crate::actions::auth::token::{AccessClaims, RealmAccess, issue, issuer};
use crate::models::{Client, Realm, UserEntity};

const DEFAULT_LIFESPAN: i64 = 60;

#[laravel::input]
pub struct TokenRequest {
    grant_type: Option<String>,
    client_id: Option<String>,
    username: Option<String>,
    password: Option<String>,
}

pub async fn store(Params(realm_name): Params<String>, request: Request) -> laravel::Result<Response> {
    let input: TokenRequest = request.parse()?;

    let Some(grant_type) = input.grant_type.as_deref() else {
        return Ok(oauth_error(
            400,
            "invalid_request",
            "Missing form parameter: grant_type",
        ));
    };

    if grant_type != "password" {
        return Ok(oauth_error(400, "unsupported_grant_type", "Unsupported grant_type"));
    }

    let (Some(client_name), Some(username), Some(password)) = (
        input.client_id.as_deref(),
        input.username.as_deref(),
        input.password.as_deref(),
    ) else {
        return Ok(oauth_error(
            400,
            "invalid_request",
            "Missing form parameter: client_id, username, and password are required",
        ));
    };

    let Some(realm) = Realm::first_where(Realm::name.eq(realm_name.as_str()))
        .await?
        .filter(|realm| realm.enabled)
    else {
        return Ok(invalid_grant());
    };

    let client = Client::query()
        .filter(Client::realm_id.eq(realm.id.as_str()))
        .filter(Client::client_id.eq(client_name))
        .first()
        .await?
        .filter(|client| client.enabled);

    let Some(client) = client else {
        return Ok(invalid_grant());
    };

    if !client.public_client || client.secret.is_some() || !client.direct_access_grants_enabled {
        return Ok(oauth_error(
            401,
            "invalid_client",
            "Invalid client or Invalid client credentials",
        ));
    }

    let user = UserEntity::query()
        .filter(UserEntity::realm_id.eq(realm.id.as_str()))
        .filter(UserEntity::username.eq(username.trim().to_lowercase()))
        .first()
        .await?;

    let Some(user) = user else {
        check_password("no-such-user", password).await?;

        return Ok(invalid_grant());
    };

    if !check_password(&user.id, password).await? || !user.enabled {
        return Ok(invalid_grant());
    }

    let key = active_signing_key(&realm.id)
        .await?
        .ok_or_else(|| laravel::Error::msg("the realm has no active signing key"))?;

    let lifespan = realm
        .access_token_lifespan
        .map(i64::from)
        .filter(|seconds| *seconds > 0)
        .unwrap_or(DEFAULT_LIFESPAN);
    let now = jsonwebtoken::get_current_timestamp() as i64;

    let claims = AccessClaims {
        iss: issuer(&realm_name),
        sub: user.id.clone(),
        azp: client_name.to_string(),
        exp: now + lifespan,
        iat: now,
        jti: uuid::Uuid::new_v4().to_string(),
        preferred_username: user.username.clone().unwrap_or_default(),
        realm_access: RealmAccess {
            roles: realm_role_names(&user.id).await?,
        },
    };

    let body = json!({ "access_token": issue(&key, &claims)?, "token_type": "Bearer", "expires_in": lifespan });

    Ok(Json(body).into_response().with_header("Cache-Control", "no-store"))
}

fn invalid_grant() -> Response {
    oauth_error(401, "invalid_grant", "Invalid user credentials")
}

fn oauth_error(status: u16, error: &str, description: &str) -> Response {
    Json(json!({ "error": error, "error_description": description }))
        .with_status(status)
        .into_response()
}
