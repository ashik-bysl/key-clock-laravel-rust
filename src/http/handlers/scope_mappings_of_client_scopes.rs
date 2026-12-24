use laravel::prelude::*;

use crate::actions::realms::lifecycle::realm_by_name;
use crate::actions::role_mappings::owner::scope_owner;
use crate::actions::role_mappings::representation::mappings_json;
use crate::http::admin_error::admin_error;

pub async fn index(Params((realm_name, scope_id)): Params<(String, String)>) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(owner) = scope_owner(&realm.id, &scope_id).await? else {
        return Ok(admin_error(404, "Client scope not found."));
    };

    Ok(Json(mappings_json(&realm.id, &owner).await?).into_response())
}
