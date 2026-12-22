use laravel::prelude::*;
use serde_json::Value;

use crate::actions::realms::lifecycle::realm_by_name;
use crate::actions::users::lookup::user_in_realm;
use crate::actions::users::representation::attributes_of;
use crate::http::admin_error::admin_error;

pub async fn show(Params((realm_name, user_id)): Params<(String, String)>) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(user) = user_in_realm(&realm.id, &user_id).await? else {
        return Ok(admin_error(404, "User not found."));
    };

    Ok(Json(Value::Object(attributes_of(&user.id).await?)).into_response())
}
