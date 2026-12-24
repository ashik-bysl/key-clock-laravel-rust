use laravel::http::NoContent;
use laravel::prelude::*;

use super::resource_server::target;
use crate::actions::authz::scopes::{
    ScopeOutcome, create_scope, delete_scope, find, scope_in_server, scope_json, update_scope, validate_scope,
};
use crate::http::admin_body::raw_json;
use crate::http::admin_error::admin_error;

const NO_SCOPE: &str = "Authorization scope not found.";
const NO_SERVER: &str = "Resource server not found.";

#[laravel::query]
pub struct ListQuery {
    name: Option<String>,
    #[serde(rename = "scopeId")]
    scope_id: Option<String>,
    first: Option<i64>,
    max: Option<i64>,
}

pub async fn index(
    Params((realm_name, client_uuid)): Params<(String, String)>,
    Query(params): Query<ListQuery>,
) -> laravel::Result<Response> {
    let (_, _, server) = match target(&realm_name, &client_uuid).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    let scopes = match find(
        &server.id,
        params.name.as_deref(),
        params.scope_id.as_deref(),
        params.first,
        params.max,
    )
    .await?
    {
        Ok(scopes) => scopes,
        Err(message) => return Ok(admin_error(400, &message)),
    };

    Ok(Json(scopes.iter().map(scope_json).collect::<Vec<_>>()).into_response())
}

pub async fn show(
    Params((realm_name, client_uuid, scope_id)): Params<(String, String, String)>,
) -> laravel::Result<Response> {
    let (_, _, server) = match target(&realm_name, &client_uuid).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    let Some(scope) = scope_in_server(&server.id, &scope_id).await? else {
        return Ok(admin_error(404, NO_SCOPE));
    };

    Ok(Json(scope_json(&scope)).into_response())
}

pub async fn store(
    Params((realm_name, client_uuid)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let (realm, client, _) = match target(&realm_name, &client_uuid).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    let Some(body) = raw_json(&request) else {
        return Ok(admin_error(400, "The body must be valid JSON."));
    };

    let input = match validate_scope(&body) {
        Ok(input) => input,
        Err(message) => return Ok(admin_error(400, &message)),
    };

    match create_scope(&realm.id, &client.id, &input).await? {
        ScopeOutcome::Saved(scope) => Ok(Json(scope_json(&scope)).into_response().with_status(201)),
        outcome => Ok(failure(outcome)),
    }
}

pub async fn update(
    Params((realm_name, client_uuid, scope_id)): Params<(String, String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let (realm, client, server) = match target(&realm_name, &client_uuid).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    if scope_in_server(&server.id, &scope_id).await?.is_none() {
        return Ok(admin_error(404, NO_SCOPE));
    }

    let Some(body) = raw_json(&request) else {
        return Ok(admin_error(400, "The body must be valid JSON."));
    };

    let input = match validate_scope(&body) {
        Ok(input) => input,
        Err(message) => return Ok(admin_error(400, &message)),
    };

    match update_scope(&realm.id, &client.id, &scope_id, &input).await? {
        ScopeOutcome::Saved(_) => Ok(NoContent.into_response()),
        outcome => Ok(failure(outcome)),
    }
}

pub async fn destroy(
    Params((realm_name, client_uuid, scope_id)): Params<(String, String, String)>,
) -> laravel::Result<Response> {
    let (realm, client, _) = match target(&realm_name, &client_uuid).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    match delete_scope(&realm.id, &client.id, &scope_id).await? {
        ScopeOutcome::Saved(_) => Ok(NoContent.into_response()),
        outcome => Ok(failure(outcome)),
    }
}

fn failure(outcome: ScopeOutcome) -> Response {
    match outcome {
        ScopeOutcome::NameUsed => admin_error(409, "Authorization scope already exists."),
        ScopeOutcome::NoServer => admin_error(404, NO_SERVER),
        ScopeOutcome::NoScope | ScopeOutcome::Saved(_) => admin_error(404, NO_SCOPE),
    }
}
