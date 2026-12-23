use laravel::http::NoContent;
use laravel::prelude::*;

use crate::actions::realms::lifecycle::realm_by_name;
use crate::actions::users::lifecycle::{UserOutcome, create_user, delete_user, update_user};
use crate::actions::users::lookup::user_in_realm;
use crate::actions::users::representation::{user_json, username_of, validate};
use crate::actions::users::search::{self, UserFilter};
use crate::http::admin_body::raw_json;
use crate::http::admin_error::admin_error;
use crate::http::handlers::realms::escape_segment;

pub async fn show(Params((realm_name, user_id)): Params<(String, String)>) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(user) = user_in_realm(&realm.id, &user_id).await? else {
        return Ok(admin_error(404, "User not found."));
    };

    Ok(Json(user_json(&user, false).await?).into_response())
}

#[laravel::query]
pub struct UserQuery {
    #[serde(rename = "briefRepresentation")]
    #[default]
    brief_representation: bool,
    username: Option<String>,
    email: Option<String>,
    #[serde(rename = "firstName")]
    first_name: Option<String>,
    #[serde(rename = "lastName")]
    last_name: Option<String>,
    search: Option<String>,
    enabled: Option<bool>,
    #[serde(rename = "emailVerified")]
    email_verified: Option<bool>,
    #[default]
    exact: bool,
    #[serde(rename = "idpAlias")]
    idp_alias: Option<String>,
    #[serde(rename = "idpUserId")]
    idp_user_id: Option<String>,
    #[serde(rename = "createdAfter")]
    created_after: Option<String>,
    #[serde(rename = "createdBefore")]
    created_before: Option<String>,
    q: Option<String>,
    first: Option<i64>,
    max: Option<i64>,
}

impl UserQuery {
    fn filter(&self) -> UserFilter {
        UserFilter {
            username: self.username.clone(),
            email: self.email.clone(),
            first_name: self.first_name.clone(),
            last_name: self.last_name.clone(),
            search: self.search.clone(),
            enabled: self.enabled,
            email_verified: self.email_verified,
            exact: self.exact,
            idp_alias: self.idp_alias.clone(),
            idp_user_id: self.idp_user_id.clone(),
            created_after: self.created_after.clone(),
            created_before: self.created_before.clone(),
            q: self.q.clone(),
        }
    }
}

pub async fn index(Params(realm_name): Params<String>, Query(params): Query<UserQuery>) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let users = match search::find(&realm.id, &params.filter(), params.first, params.max).await? {
        Ok(users) => users,
        Err(message) => return Ok(admin_error(400, &message)),
    };
    let mut out = Vec::new();

    for user in &users {
        out.push(user_json(user, params.brief_representation).await?);
    }

    Ok(Json(out).into_response())
}

pub async fn count(Params(realm_name): Params<String>, Query(params): Query<UserQuery>) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    match search::count(&realm.id, &params.filter()).await? {
        Ok(total) => Ok(Json(total).into_response()),
        Err(message) => Ok(admin_error(400, &message)),
    }
}

pub async fn store(Params(realm_name): Params<String>, request: Request) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Ok(body) = raw_json(&request).ok_or(()) else {
        return Ok(admin_error(400, "The body must be valid JSON."));
    };

    if let Err(message) = validate(&body) {
        return Ok(admin_error(400, &message));
    }

    let body = body.as_object().expect("validated as an object");

    if username_of(body).is_none() {
        return Ok(admin_error(400, "The username is required."));
    }

    match create_user(&realm, body).await? {
        UserOutcome::Saved(id) => Ok(String::new().with_status(201).into_response().with_header(
            "Location",
            format!(
                "{}/admin/realms/{}/users/{id}",
                laravel::config().app.url,
                escape_segment(&realm_name)
            ),
        )),
        UserOutcome::NameUsed => Ok(admin_error(409, "User exists with same username.")),
        UserOutcome::EmailUsed => Ok(admin_error(409, "User exists with same email.")),
        UserOutcome::PasswordRejected(message) => Ok(admin_error(400, &message)),
    }
}

pub async fn update(
    Params((realm_name, user_id)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(user) = user_in_realm(&realm.id, &user_id).await? else {
        return Ok(admin_error(404, "User not found."));
    };

    let Ok(body) = raw_json(&request).ok_or(()) else {
        return Ok(admin_error(400, "The body must be valid JSON."));
    };

    if let Err(message) = validate(&body) {
        return Ok(admin_error(400, &message));
    }

    match update_user(&realm, &user, body.as_object().expect("validated as an object")).await? {
        UserOutcome::Saved(_) => Ok(NoContent.into_response()),
        UserOutcome::NameUsed => Ok(admin_error(409, "User exists with same username.")),
        UserOutcome::EmailUsed => Ok(admin_error(409, "User exists with same email.")),
        UserOutcome::PasswordRejected(message) => Ok(admin_error(400, &message)),
    }
}

pub async fn destroy(Params((realm_name, user_id)): Params<(String, String)>) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(user) = user_in_realm(&realm.id, &user_id).await? else {
        return Ok(admin_error(404, "User not found."));
    };

    delete_user(&realm.id, &user.id).await?;

    Ok(NoContent.into_response())
}
