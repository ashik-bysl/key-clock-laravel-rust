use laravel::http::NoContent;
use laravel::prelude::*;
use serde_json::{Map, Value};

use crate::actions::realms::lifecycle::realm_by_name;
use crate::actions::roles::lifecycle::{RoleOutcome, create_role, delete_role, update_role};
use crate::actions::roles::lookup::role_named;
use crate::actions::roles::representation::{name_of, role_json, roles_json, validate};
use crate::actions::roles::search;
use crate::http::admin_body::raw_json;
use crate::http::admin_error::admin_error;
use crate::http::handlers::realms::escape_segment;

#[laravel::query]
pub struct RoleQuery {
    pub search: Option<String>,
    pub first: Option<i64>,
    pub max: Option<i64>,
    #[serde(rename = "briefRepresentation")]
    pub brief_representation: Option<bool>,
}

pub async fn index(Params(realm_name): Params<String>, Query(params): Query<RoleQuery>) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let roles = match search::find(&realm.id, None, params.search.as_deref(), params.first, params.max).await? {
        Ok(roles) => roles,
        Err(message) => return Ok(admin_error(400, &message)),
    };
    let full = params.brief_representation == Some(false);

    Ok(Json(roles_json(&roles, full).await?).into_response())
}

pub async fn show(Params((realm_name, role_name)): Params<(String, String)>) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(role) = role_named(&realm.id, None, &role_name).await? else {
        return Ok(admin_error(404, "Role not found."));
    };

    Ok(Json(role_json(&role, true).await?).into_response())
}

pub async fn store(Params(realm_name): Params<String>, request: Request) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let body = match valid_body(&request, true) {
        Ok(body) => body,
        Err(response) => return Ok(response),
    };
    let container = format!(
        "{}/admin/realms/{}",
        laravel::config().app.url,
        escape_segment(&realm_name)
    );

    outcome_response(create_role(&realm, None, &body).await?, &container)
}

pub async fn update(
    Params((realm_name, role_name)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(role) = role_named(&realm.id, None, &role_name).await? else {
        return Ok(admin_error(404, "Role not found."));
    };

    let body = match valid_body(&request, false) {
        Ok(body) => body,
        Err(response) => return Ok(response),
    };

    outcome_response(update_role(&realm, &role.id, &body).await?, "")
}

pub async fn destroy(Params((realm_name, role_name)): Params<(String, String)>) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(role) = role_named(&realm.id, None, &role_name).await? else {
        return Ok(admin_error(404, "Role not found."));
    };

    outcome_response(delete_role(&realm, &role.id).await?, "")
}

/// The JSON object of a request, or the 400 to send back. A create request must carry a `name`.
pub fn valid_body(request: &Request, creating: bool) -> Result<Map<String, Value>, Response> {
    let Some(body) = raw_json(request) else {
        return Err(admin_error(400, "The body must be valid JSON."));
    };

    if let Err(message) = validate(&body) {
        return Err(admin_error(400, &message));
    }

    let body = body.as_object().expect("validated as an object").clone();

    if creating && name_of(&body).is_none() {
        return Err(admin_error(400, "The name is required."));
    }

    Ok(body)
}

/// `container` is the URL of the realm or client the role lives in, for the `Location` of a created role.
pub fn outcome_response(outcome: RoleOutcome, container: &str) -> laravel::Result<Response> {
    Ok(match outcome {
        RoleOutcome::Created(name) => String::new()
            .with_status(201)
            .into_response()
            .with_header("Location", format!("{container}/roles/{}", escape_segment(&name))),
        RoleOutcome::Saved => NoContent.into_response(),
        RoleOutcome::NameUsed => admin_error(409, "Role with the same name exists."),
        RoleOutcome::NotFound => admin_error(404, "Role not found."),
        RoleOutcome::Protected(message) => admin_error(400, message),
    })
}
