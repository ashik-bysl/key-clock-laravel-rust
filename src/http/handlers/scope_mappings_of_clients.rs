use laravel::prelude::*;

use crate::actions::realms::lifecycle::realm_by_name;
use crate::actions::role_mappings::owner::client_owner;
use crate::actions::role_mappings::representation::mappings_json;
use crate::http::admin_error::admin_error;

pub async fn index(Params((realm_name, client_id)): Params<(String, String)>) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(owner) = client_owner(&realm.id, &client_id).await? else {
        return Ok(admin_error(404, "Client not found."));
    };

    Ok(Json(mappings_json(&realm.id, &owner).await?).into_response())
}
