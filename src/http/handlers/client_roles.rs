use laravel::prelude::*;

use crate::actions::clients::lookup::client_in_realm;
use crate::actions::realms::lifecycle::realm_by_name;
use crate::actions::roles::lifecycle::{create_role, delete_role, update_role};
use crate::actions::roles::lookup::role_named;
use crate::actions::roles::representation::{role_json, roles_json};
use crate::actions::roles::search;
use crate::http::admin_error::admin_error;
use crate::http::handlers::realm_roles::{RoleQuery, outcome_response, valid_body};
use crate::http::handlers::realms::escape_segment;
use crate::models::{Client, Realm};

/// The realm and client the path names, or the 404 to send back.
async fn container(realm_name: &str, client_uuid: &str) -> laravel::Result<Result<(Realm, Client), Response>> {
    let Some(realm) = realm_by_name(realm_name).await? else {
        return Ok(Err(admin_error(404, "Realm not found.")));
    };

    let Some(client) = client_in_realm(&realm.id, client_uuid).await? else {
        return Ok(Err(admin_error(404, "Client not found.")));
    };

    Ok(Ok((realm, client)))
}

pub async fn index(
    Params((realm_name, client_uuid)): Params<(String, String)>,
    Query(params): Query<RoleQuery>,
) -> laravel::Result<Response> {
    let (realm, client) = match container(&realm_name, &client_uuid).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    let roles = match search::find(
        &realm.id,
        Some(&client.id),
        params.search.as_deref(),
        params.first,
        params.max,
    )
    .await?
    {
        Ok(roles) => roles,
        Err(message) => return Ok(admin_error(400, &message)),
    };
    let full = params.brief_representation == Some(false);

    Ok(Json(roles_json(&roles, full).await?).into_response())
}

pub async fn show(
    Params((realm_name, client_uuid, role_name)): Params<(String, String, String)>,
) -> laravel::Result<Response> {
    let (realm, client) = match container(&realm_name, &client_uuid).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    let Some(role) = role_named(&realm.id, Some(&client.id), &role_name).await? else {
        return Ok(admin_error(404, "Role not found."));
    };

    Ok(Json(role_json(&role, true).await?).into_response())
}

pub async fn store(
    Params((realm_name, client_uuid)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let (realm, client) = match container(&realm_name, &client_uuid).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    let body = match valid_body(&request, true) {
        Ok(body) => body,
        Err(response) => return Ok(response),
    };
    let location = format!(
        "{}/admin/realms/{}/clients/{}",
        laravel::config().app.url,
        escape_segment(&realm_name),
        escape_segment(&client.id)
    );

    outcome_response(create_role(&realm, Some(&client), &body).await?, &location)
}

pub async fn update(
    Params((realm_name, client_uuid, role_name)): Params<(String, String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let (realm, client) = match container(&realm_name, &client_uuid).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    let Some(role) = role_named(&realm.id, Some(&client.id), &role_name).await? else {
        return Ok(admin_error(404, "Role not found."));
    };

    let body = match valid_body(&request, false) {
        Ok(body) => body,
        Err(response) => return Ok(response),
    };

    outcome_response(update_role(&realm, &role.id, &body).await?, "")
}

pub async fn destroy(
    Params((realm_name, client_uuid, role_name)): Params<(String, String, String)>,
) -> laravel::Result<Response> {
    let (realm, client) = match container(&realm_name, &client_uuid).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    let Some(role) = role_named(&realm.id, Some(&client.id), &role_name).await? else {
        return Ok(admin_error(404, "Role not found."));
    };

    outcome_response(delete_role(&realm, &role.id).await?, "")
}
