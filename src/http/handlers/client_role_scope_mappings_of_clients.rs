use laravel::prelude::*;

use crate::actions::clients::lookup::client_in_realm;
use crate::actions::realms::lifecycle::realm_by_name;
use crate::actions::role_mappings::direct;
use crate::actions::role_mappings::effective;
use crate::actions::role_mappings::owner::{Level, Owner, client_owner};
use crate::actions::roles::representation::roles_json;
use crate::http::admin_body::raw_json;
use crate::http::admin_error::admin_error;
use crate::http::role_mapping_support::{BriefQuery, delete_body, outcome_response};
use crate::models::Realm;

type Path = Params<(String, String, String)>;

pub async fn index(Params((realm_name, client_id, client_uuid)): Path) -> laravel::Result<Response> {
    let (realm, owner, level) = match target(&realm_name, &client_id, &client_uuid).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    let roles = direct::roles(&realm.id, &owner, &level).await?;

    Ok(Json(roles_json(&roles, false).await?).into_response())
}

pub async fn available(
    Params((realm_name, client_id, client_uuid)): Path,
    Query(params): Query<BriefQuery>,
) -> laravel::Result<Response> {
    let (realm, owner, level) = match target(&realm_name, &client_id, &client_uuid).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    let roles = effective::assignable(&realm.id, &owner, &level).await?;

    Ok(Json(roles_json(&roles, params.full()).await?).into_response())
}

pub async fn composite(
    Params((realm_name, client_id, client_uuid)): Path,
    Query(params): Query<BriefQuery>,
) -> laravel::Result<Response> {
    let (realm, owner, level) = match target(&realm_name, &client_id, &client_uuid).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    let roles = effective::roles(&realm.id, &owner, &level).await?;

    Ok(Json(roles_json(&roles, params.full()).await?).into_response())
}

pub async fn store(Params((realm_name, client_id, client_uuid)): Path, request: Request) -> laravel::Result<Response> {
    let (realm, owner, level) = match target(&realm_name, &client_id, &client_uuid).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };
    let Some(body) = raw_json(&request) else {
        return Ok(admin_error(400, "The body must be a JSON array of roles."));
    };

    let outcome = direct::add(&realm, &owner, &level, &body).await?;

    Ok(outcome_response(outcome))
}

pub async fn destroy(
    Params((realm_name, client_id, client_uuid)): Path,
    request: Request,
) -> laravel::Result<Response> {
    let (realm, owner, level) = match target(&realm_name, &client_id, &client_uuid).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };
    let body = match delete_body(&request) {
        Ok(body) => body,
        Err(response) => return Ok(response),
    };

    let outcome = direct::remove(&realm, &owner, &level, body.as_ref()).await?;

    Ok(outcome_response(outcome))
}

async fn target(
    realm_name: &str,
    owner_id: &str,
    client_uuid: &str,
) -> laravel::Result<Result<(Realm, Owner, Level), Response>> {
    let Some(realm) = realm_by_name(realm_name).await? else {
        return Ok(Err(admin_error(404, "Realm not found.")));
    };

    let Some(owner) = client_owner(&realm.id, owner_id).await? else {
        return Ok(Err(admin_error(404, "Client not found.")));
    };

    let Some(client) = client_in_realm(&realm.id, client_uuid).await? else {
        return Ok(Err(admin_error(404, "Client not found.")));
    };

    Ok(Ok((realm, owner, Level::Client(client.id))))
}
