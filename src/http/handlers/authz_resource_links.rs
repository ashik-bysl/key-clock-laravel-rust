use laravel::prelude::*;
use serde_json::Value;

use super::authz_resources::NO_RESOURCE;
use super::resource_server::target;
use crate::actions::authz::links::{permissions_json, permissions_of_resource, scopes_of_resource};
use crate::actions::authz::resources::{attributes_of, resource_in_server};
use crate::actions::authz::scopes::scope_json;
use crate::http::admin_error::admin_error;

pub async fn attributes(
    Params((realm_name, client_uuid, resource_id)): Params<(String, String, String)>,
) -> laravel::Result<Response> {
    let (_, _, server) = match target(&realm_name, &client_uuid).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    let Some(resource) = resource_in_server(&server.id, &resource_id).await? else {
        return Ok(admin_error(404, NO_RESOURCE));
    };

    let mut found = attributes_of(std::slice::from_ref(&resource.id)).await?;

    Ok(Json(Value::Object(found.remove(&resource.id).unwrap_or_default())).into_response())
}

pub async fn permissions(
    Params((realm_name, client_uuid, resource_id)): Params<(String, String, String)>,
) -> laravel::Result<Response> {
    let (_, _, server) = match target(&realm_name, &client_uuid).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    let Some(resource) = resource_in_server(&server.id, &resource_id).await? else {
        return Ok(admin_error(404, NO_RESOURCE));
    };

    let found = permissions_of_resource(&resource.id).await?;

    Ok(Json(permissions_json(&found)).into_response())
}

pub async fn scopes(
    Params((realm_name, client_uuid, resource_id)): Params<(String, String, String)>,
) -> laravel::Result<Response> {
    let (_, _, server) = match target(&realm_name, &client_uuid).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    let Some(resource) = resource_in_server(&server.id, &resource_id).await? else {
        return Ok(admin_error(404, NO_RESOURCE));
    };

    let found = scopes_of_resource(&resource.id).await?;

    Ok(Json(found.iter().map(scope_json).collect::<Vec<_>>()).into_response())
}
