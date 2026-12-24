use laravel::prelude::*;

use super::resource_server::target;
use crate::actions::authz::links::{permissions_json, permissions_of_scope, resources_json, resources_of_scope};
use crate::actions::authz::scopes::scope_in_server;
use crate::http::admin_error::admin_error;

const NO_SCOPE: &str = "Authorization scope not found.";

pub async fn resources(
    Params((realm_name, client_uuid, scope_id)): Params<(String, String, String)>,
) -> laravel::Result<Response> {
    let (_, _, server) = match target(&realm_name, &client_uuid).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    let Some(scope) = scope_in_server(&server.id, &scope_id).await? else {
        return Ok(admin_error(404, NO_SCOPE));
    };

    let found = resources_of_scope(&scope.id).await?;

    Ok(Json(resources_json(&found).await?).into_response())
}

pub async fn permissions(
    Params((realm_name, client_uuid, scope_id)): Params<(String, String, String)>,
) -> laravel::Result<Response> {
    let (_, _, server) = match target(&realm_name, &client_uuid).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    let Some(scope) = scope_in_server(&server.id, &scope_id).await? else {
        return Ok(admin_error(404, NO_SCOPE));
    };

    let found = permissions_of_scope(&scope.id).await?;

    Ok(Json(permissions_json(&found)).into_response())
}
