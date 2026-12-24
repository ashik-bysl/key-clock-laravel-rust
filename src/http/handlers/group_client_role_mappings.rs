use laravel::prelude::*;

use crate::actions::clients::lookup::client_in_realm;
use crate::actions::groups::lookup::group_in_realm;
use crate::actions::realms::lifecycle::realm_by_name;
use crate::actions::role_mappings::direct;
use crate::actions::role_mappings::effective;
use crate::actions::role_mappings::owner::{Level, Owner};
use crate::actions::roles::representation::roles_json;

use crate::http::admin_body::raw_json;
use crate::http::admin_error::admin_error;
use crate::http::role_mapping_support::{BriefQuery, delete_body, outcome_response};
use crate::models::Realm;

type Path = Params<(String, String, String)>;

pub async fn index(Params((realm_name, group_id, client_uuid)): Path) -> laravel::Result<Response> {
    let (realm, owner, level) = match target(&realm_name, &group_id, &client_uuid).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    let roles = direct::roles(&realm.id, &owner, &level).await?;

    Ok(Json(roles_json(&roles, false).await?).into_response())
}

pub async fn available(
    Params((realm_name, group_id, client_uuid)): Path,
    Query(params): Query<BriefQuery>,
) -> laravel::Result<Response> {
    let (realm, owner, level) = match target(&realm_name, &group_id, &client_uuid).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    let roles = effective::assignable(&realm.id, &owner, &level).await?;

    Ok(Json(roles_json(&roles, params.full()).await?).into_response())
}

pub async fn composite(
    Params((realm_name, group_id, client_uuid)): Path,
    Query(params): Query<BriefQuery>,
) -> laravel::Result<Response> {
    let (realm, owner, level) = match target(&realm_name, &group_id, &client_uuid).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    let roles = effective::roles(&realm.id, &owner, &level).await?;

    Ok(Json(roles_json(&roles, params.full()).await?).into_response())
}

pub async fn store(Params((realm_name, group_id, client_uuid)): Path, request: Request) -> laravel::Result<Response> {
    let (realm, owner, level) = match target(&realm_name, &group_id, &client_uuid).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };
    let Some(body) = raw_json(&request) else {
        return Ok(admin_error(400, "The body must be a JSON array of roles."));
    };

    Ok(outcome_response(direct::add(&realm, &owner, &level, &body).await?))
}

pub async fn destroy(Params((realm_name, group_id, client_uuid)): Path, request: Request) -> laravel::Result<Response> {
    let (realm, owner, level) = match target(&realm_name, &group_id, &client_uuid).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };
    let body = match delete_body(&request) {
        Ok(body) => body,
        Err(response) => return Ok(response),
    };

    Ok(outcome_response(
        direct::remove(&realm, &owner, &level, body.as_ref()).await?,
    ))
}

async fn target(
    realm_name: &str,
    group_id: &str,
    client_uuid: &str,
) -> laravel::Result<Result<(Realm, Owner, Level), Response>> {
    let Some(realm) = realm_by_name(realm_name).await? else {
        return Ok(Err(admin_error(404, "Realm not found.")));
    };

    let Some(group) = group_in_realm(&realm.id, group_id).await? else {
        return Ok(Err(admin_error(404, "Group not found.")));
    };

    let Some(client) = client_in_realm(&realm.id, client_uuid).await? else {
        return Ok(Err(admin_error(404, "Client not found.")));
    };

    Ok(Ok((realm, Owner::Group(group.id), Level::Client(client.id))))
}
