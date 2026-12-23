use laravel::prelude::*;

use crate::actions::protocol_mappers::owner::{OwnerKind, scope_owner};
use crate::actions::protocol_mappers::representation::{mappers_json, mappers_of};
use crate::actions::realms::lifecycle::realm_by_name;
use crate::http::admin_error::admin_error;

pub async fn index(
    Params((realm_name, scope_id, protocol)): Params<(String, String, String)>,
) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(owner) = scope_owner(&realm.id, &scope_id).await? else {
        return Ok(admin_error(404, OwnerKind::Scope.missing()));
    };

    Ok(Json(mappers_json(&mappers_of(&owner, Some(&protocol)).await?).await?).into_response())
}
