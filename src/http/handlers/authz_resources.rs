use laravel::http::NoContent;
use laravel::prelude::*;

use super::realms::escape_segment;
use super::resource_server::target;
use crate::actions::authz::links::resources_json;
use crate::actions::authz::resources::{
    Filters, ResourceOutcome, create_resource, delete_resource, detail_json, find, resource_in_server, update_resource,
    validate_resource,
};
use crate::http::admin_body::raw_json;
use crate::http::admin_error::admin_error;

pub const NO_RESOURCE: &str = "Authorization resource not found.";

#[laravel::query]
pub struct ListQuery {
    name: Option<String>,
    #[serde(rename = "exactName")]
    exact_name: Option<bool>,
    uri: Option<String>,
    owner: Option<String>,
    #[serde(rename = "type")]
    kind: Option<String>,
    scope: Option<String>,
    #[serde(rename = "_id")]
    id: Option<String>,
    deep: Option<bool>,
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

    let filters = Filters {
        name: params.name.as_deref(),
        exact_name: params.exact_name.unwrap_or(false),
        uri: params.uri.as_deref(),
        owner: params.owner.as_deref(),
        kind: params.kind.as_deref(),
        scope: params.scope.as_deref(),
        id: params.id.as_deref(),
    };

    let resources = match find(&server.id, &filters, params.first, params.max).await? {
        Ok(resources) => resources,
        Err(message) => return Ok(admin_error(400, &message)),
    };

    let body = if params.deep.unwrap_or(false) {
        detail_json(&resources).await?
    } else {
        resources_json(&resources).await?
    };

    Ok(Json(body).into_response())
}

pub async fn show(
    Params((realm_name, client_uuid, resource_id)): Params<(String, String, String)>,
) -> laravel::Result<Response> {
    let (_, _, server) = match target(&realm_name, &client_uuid).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    let Some(resource) = resource_in_server(&server.id, &resource_id).await? else {
        return Ok(admin_error(404, NO_RESOURCE));
    };

    let mut detail = detail_json(&[resource]).await?;

    Ok(Json(detail.remove(0)).into_response())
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

    let input = match validate_resource(&body) {
        Ok(input) => input,
        Err(message) => return Ok(admin_error(400, &message)),
    };

    match create_resource(&realm.id, &client.id, &input).await? {
        ResourceOutcome::Saved(resource) => {
            let mut detail = detail_json(std::slice::from_ref(&resource)).await?;
            let location = format!(
                "{}/admin/realms/{}/clients/{}/authz/resource-server/resource/{}",
                laravel::config().app.url,
                escape_segment(&realm_name),
                escape_segment(&client_uuid),
                resource.id
            );

            Ok(Json(detail.remove(0))
                .into_response()
                .with_status(201)
                .with_header("Location", location))
        }
        outcome => Ok(failure(outcome)),
    }
}

pub async fn update(
    Params((realm_name, client_uuid, resource_id)): Params<(String, String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let (realm, client, server) = match target(&realm_name, &client_uuid).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    if resource_in_server(&server.id, &resource_id).await?.is_none() {
        return Ok(admin_error(404, NO_RESOURCE));
    }

    let Some(body) = raw_json(&request) else {
        return Ok(admin_error(400, "The body must be valid JSON."));
    };

    let input = match validate_resource(&body) {
        Ok(input) => input,
        Err(message) => return Ok(admin_error(400, &message)),
    };

    match update_resource(&realm.id, &client.id, &resource_id, &input).await? {
        ResourceOutcome::Saved(_) => Ok(NoContent.into_response()),
        outcome => Ok(failure(outcome)),
    }
}

pub async fn destroy(
    Params((realm_name, client_uuid, resource_id)): Params<(String, String, String)>,
) -> laravel::Result<Response> {
    let (realm, client, _) = match target(&realm_name, &client_uuid).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    match delete_resource(&realm.id, &client.id, &resource_id).await? {
        ResourceOutcome::Saved(_) => Ok(NoContent.into_response()),
        outcome => Ok(failure(outcome)),
    }
}

fn failure(outcome: ResourceOutcome) -> Response {
    match outcome {
        ResourceOutcome::NameUsed => admin_error(409, "Authorization resource already exists."),
        ResourceOutcome::NoServer => admin_error(404, "Resource server not found."),
        ResourceOutcome::NoScope => admin_error(400, "Authorization scope not found."),
        ResourceOutcome::NoResource | ResourceOutcome::Saved(_) => admin_error(404, NO_RESOURCE),
    }
}
