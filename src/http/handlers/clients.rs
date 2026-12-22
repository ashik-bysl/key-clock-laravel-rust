use laravel::prelude::*;

use crate::actions::clients::lookup::client_in_realm;
use crate::actions::clients::representation::client_json;
use crate::actions::realms::lifecycle::realm_by_name;
use crate::http::admin_error::admin_error;

pub async fn show(Params((realm_name, client_uuid)): Params<(String, String)>) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(client) = client_in_realm(&realm.id, &client_uuid).await? else {
        return Ok(admin_error(404, "Client not found."));
    };

    Ok(Json(client_json(&client).await?).into_response())
}
