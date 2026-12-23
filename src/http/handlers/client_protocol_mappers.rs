use laravel::prelude::*;

use crate::actions::protocol_mappers::owner::{OwnerKind, client_owner};
use crate::actions::protocol_mappers::representation::{mapper_in_owner, mapper_json, mappers_json, mappers_of};
use crate::actions::realms::lifecycle::realm_by_name;
use crate::http::admin_error::admin_error;

pub async fn index(Params((realm_name, client_id)): Params<(String, String)>) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(owner) = client_owner(&realm.id, &client_id).await? else {
        return Ok(admin_error(404, OwnerKind::Client.missing()));
    };

    Ok(Json(mappers_json(&mappers_of(&owner, None).await?).await?).into_response())
}

pub async fn show(
    Params((realm_name, client_id, mapper_id)): Params<(String, String, String)>,
) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(owner) = client_owner(&realm.id, &client_id).await? else {
        return Ok(admin_error(404, OwnerKind::Client.missing()));
    };

    let Some(mapper) = mapper_in_owner(&owner, &mapper_id).await? else {
        return Ok(admin_error(404, "Protocol mapper not found."));
    };

    Ok(Json(mapper_json(&mapper).await?).into_response())
}
