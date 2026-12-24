use laravel::prelude::*;

use crate::actions::realms::lifecycle::realm_by_name;
use crate::actions::role_mappings::direct;
use crate::actions::role_mappings::effective;
use crate::actions::role_mappings::owner::{Level, Owner, client_owner};
use crate::actions::roles::representation::roles_json;
use crate::http::admin_error::admin_error;
use crate::http::role_mapping_support::BriefQuery;
use crate::models::Realm;

pub async fn index(Params((realm_name, client_id)): Params<(String, String)>) -> laravel::Result<Response> {
    let (realm, owner) = match target(&realm_name, &client_id).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    let roles = direct::roles(&realm.id, &owner, &Level::Realm).await?;

    Ok(Json(roles_json(&roles, false).await?).into_response())
}

pub async fn available(
    Params((realm_name, client_id)): Params<(String, String)>,
    Query(params): Query<BriefQuery>,
) -> laravel::Result<Response> {
    let (realm, owner) = match target(&realm_name, &client_id).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    let roles = effective::assignable(&realm.id, &owner, &Level::Realm).await?;

    Ok(Json(roles_json(&roles, params.full()).await?).into_response())
}

pub async fn composite(
    Params((realm_name, client_id)): Params<(String, String)>,
    Query(params): Query<BriefQuery>,
) -> laravel::Result<Response> {
    let (realm, owner) = match target(&realm_name, &client_id).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    let roles = effective::roles(&realm.id, &owner, &Level::Realm).await?;

    Ok(Json(roles_json(&roles, params.full()).await?).into_response())
}

async fn target(realm_name: &str, id: &str) -> laravel::Result<Result<(Realm, Owner), Response>> {
    let Some(realm) = realm_by_name(realm_name).await? else {
        return Ok(Err(admin_error(404, "Realm not found.")));
    };

    let Some(owner) = client_owner(&realm.id, id).await? else {
        return Ok(Err(admin_error(404, "Client not found.")));
    };

    Ok(Ok((realm, owner)))
}
