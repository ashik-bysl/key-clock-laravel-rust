use laravel::prelude::*;

use crate::actions::clients::lookup::client_in_realm;
use crate::actions::realms::lifecycle::realm_by_name;
use crate::actions::roles::lookup::role_named;
use crate::http::admin_error::admin_error;
use crate::http::handlers::realm_role_holders::{HolderQuery, groups_with, users_with};
use crate::models::{KeycloakRole, Realm};

pub async fn users(
    Params((realm_name, client_uuid, role_name)): Params<(String, String, String)>,
    Query(params): Query<HolderQuery>,
) -> laravel::Result<Response> {
    let (realm, role) = match target(&realm_name, &client_uuid, &role_name).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    users_with(&realm, &role, &params).await
}

pub async fn groups(
    Params((realm_name, client_uuid, role_name)): Params<(String, String, String)>,
    Query(params): Query<HolderQuery>,
) -> laravel::Result<Response> {
    let (realm, role) = match target(&realm_name, &client_uuid, &role_name).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    groups_with(&realm, &role, &params).await
}

async fn target(
    realm_name: &str,
    client_uuid: &str,
    role_name: &str,
) -> laravel::Result<Result<(Realm, KeycloakRole), Response>> {
    let Some(realm) = realm_by_name(realm_name).await? else {
        return Ok(Err(admin_error(404, "Realm not found.")));
    };

    let Some(client) = client_in_realm(&realm.id, client_uuid).await? else {
        return Ok(Err(admin_error(404, "Client not found.")));
    };

    let Some(role) = role_named(&realm.id, Some(&client.id), role_name).await? else {
        return Ok(Err(admin_error(404, "Role not found.")));
    };

    Ok(Ok((realm, role)))
}
