use laravel::http::NoContent;
use laravel::prelude::*;

use crate::actions::client_scopes::lifecycle::{ScopeOutcome, create_scope, delete_scope, update_scope};
use crate::actions::client_scopes::lookup::scope_in_realm;
use crate::actions::client_scopes::representation::{name_of, scope_json, scopes_json, validate};
use crate::actions::realms::lifecycle::realm_by_name;
use crate::http::admin_body::raw_json;
use crate::http::admin_error::admin_error;
use crate::http::handlers::realms::escape_segment;
use crate::models::ClientScope;

pub async fn index(Params(realm_name): Params<String>) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let scopes = ClientScope::query()
        .filter(ClientScope::realm_id.eq(realm.id.as_str()))
        .order_by("name")
        .order_by("id")
        .get()
        .await?;

    Ok(Json(scopes_json(&scopes).await?).into_response())
}

pub async fn show(Params((realm_name, scope_id)): Params<(String, String)>) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(scope) = scope_in_realm(&realm.id, &scope_id).await? else {
        return Ok(admin_error(404, "Client scope not found."));
    };

    Ok(Json(scope_json(&scope).await?).into_response())
}

pub async fn store(Params(realm_name): Params<String>, request: Request) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(body) = raw_json(&request) else {
        return Ok(admin_error(400, "The body must be valid JSON."));
    };

    if let Err(message) = validate(&body) {
        return Ok(admin_error(400, &message));
    }

    let body = body.as_object().expect("validated as an object");

    if name_of(body).is_none() {
        return Ok(admin_error(400, "The name is required."));
    }

    match create_scope(&realm, body).await? {
        ScopeOutcome::Saved(id) => Ok(String::new().with_status(201).into_response().with_header(
            "Location",
            format!(
                "{}/admin/realms/{}/client-scopes/{}",
                laravel::config().app.url,
                escape_segment(&realm_name),
                escape_segment(&id)
            ),
        )),
        ScopeOutcome::NameUsed => Ok(admin_error(409, "Client scope already exists.")),
        ScopeOutcome::NotFound => Ok(admin_error(404, "Realm not found.")),
    }
}

pub async fn update(
    Params((realm_name, scope_id)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    if scope_in_realm(&realm.id, &scope_id).await?.is_none() {
        return Ok(admin_error(404, "Client scope not found."));
    }

    let Some(body) = raw_json(&request) else {
        return Ok(admin_error(400, "The body must be valid JSON."));
    };

    if let Err(message) = validate(&body) {
        return Ok(admin_error(400, &message));
    }

    let body = body.as_object().expect("validated as an object");

    match update_scope(&realm, &scope_id, body).await? {
        ScopeOutcome::Saved(_) => Ok(NoContent.into_response()),
        ScopeOutcome::NameUsed => Ok(admin_error(409, "Client scope already exists.")),
        ScopeOutcome::NotFound => Ok(admin_error(404, "Client scope not found.")),
    }
}

pub async fn destroy(Params((realm_name, scope_id)): Params<(String, String)>) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    if !delete_scope(&realm.id, &scope_id).await? {
        return Ok(admin_error(404, "Client scope not found."));
    }

    Ok(NoContent.into_response())
}
