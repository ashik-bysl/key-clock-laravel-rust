use laravel::http::NoContent;
use laravel::prelude::*;

use crate::actions::realms::lifecycle::realm_by_name;
use crate::actions::role_mappings::direct::{self, MappingOutcome};
use crate::actions::role_mappings::effective;
use crate::actions::role_mappings::owner::{Level, Owner};
use crate::actions::roles::representation::roles_json;
use crate::actions::users::lookup::user_in_realm;
use crate::http::admin_body::raw_json;
use crate::http::admin_error::admin_error;
use crate::models::{Realm, UserEntity};

#[laravel::query]
pub struct BriefQuery {
    #[serde(rename = "briefRepresentation")]
    pub brief_representation: Option<bool>,
}

impl BriefQuery {
    pub fn full(&self) -> bool {
        self.brief_representation == Some(false)
    }
}

pub async fn index(Params((realm_name, user_id)): Params<(String, String)>) -> laravel::Result<Response> {
    let (realm, user) = match target(&realm_name, &user_id).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    let roles = direct::roles(&realm.id, &Owner::User(user.id), &Level::Realm).await?;

    Ok(Json(roles_json(&roles, false).await?).into_response())
}

pub async fn available(
    Params((realm_name, user_id)): Params<(String, String)>,
    Query(params): Query<BriefQuery>,
) -> laravel::Result<Response> {
    let (realm, user) = match target(&realm_name, &user_id).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    let roles = effective::assignable(&realm.id, &Owner::User(user.id), &Level::Realm).await?;

    Ok(Json(roles_json(&roles, params.full()).await?).into_response())
}

pub async fn composite(
    Params((realm_name, user_id)): Params<(String, String)>,
    Query(params): Query<BriefQuery>,
) -> laravel::Result<Response> {
    let (realm, user) = match target(&realm_name, &user_id).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    let roles = effective::roles(&realm.id, &Owner::User(user.id), &Level::Realm).await?;

    Ok(Json(roles_json(&roles, params.full()).await?).into_response())
}

pub async fn store(
    Params((realm_name, user_id)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let (realm, user) = match target(&realm_name, &user_id).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };
    let Some(body) = raw_json(&request) else {
        return Ok(admin_error(400, "The body must be a JSON array of roles."));
    };

    let outcome = direct::add(&realm, &Owner::User(user.id), &Level::Realm, &body).await?;

    Ok(outcome_response(outcome))
}

pub async fn destroy(
    Params((realm_name, user_id)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let (realm, user) = match target(&realm_name, &user_id).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };
    let body = match delete_body(&request) {
        Ok(body) => body,
        Err(response) => return Ok(response),
    };

    let outcome = direct::remove(&realm, &Owner::User(user.id), &Level::Realm, body.as_ref()).await?;

    Ok(outcome_response(outcome))
}

/// `None` when the request carries no content at all, which means "every mapping".
pub fn delete_body(request: &Request) -> Result<Option<serde_json::Value>, Response> {
    let invalid = || admin_error(400, "The body must be a JSON array of roles.");

    match request.content() {
        Some(bytes) if !bytes.is_empty() => raw_json(request).map(Some).ok_or_else(invalid),
        Some(_) => Ok(None),
        // A multipart body is also `None`; it must not read as "no body".
        None if request
            .header("content-type")
            .is_some_and(|kind| kind.starts_with("multipart/")) =>
        {
            Err(invalid())
        }
        None => Ok(None),
    }
}

pub fn outcome_response(outcome: MappingOutcome) -> Response {
    match outcome {
        MappingOutcome::Done => NoContent.into_response(),
        MappingOutcome::NotFound(message) => admin_error(404, message),
        MappingOutcome::Invalid(message) => admin_error(400, &message),
    }
}

async fn target(realm_name: &str, user_id: &str) -> laravel::Result<Result<(Realm, UserEntity), Response>> {
    let Some(realm) = realm_by_name(realm_name).await? else {
        return Ok(Err(admin_error(404, "Realm not found.")));
    };

    let Some(user) = user_in_realm(&realm.id, user_id).await? else {
        return Ok(Err(admin_error(404, "User not found.")));
    };

    Ok(Ok((realm, user)))
}
