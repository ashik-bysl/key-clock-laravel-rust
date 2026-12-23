use laravel::prelude::*;

use crate::actions::groups::lookup::group_in_realm;
use crate::actions::realms::lifecycle::realm_by_name;
use crate::actions::role_mappings::owner::Owner;
use crate::actions::role_mappings::representation::mappings_json;
use crate::http::admin_error::admin_error;

pub async fn index(Params((realm_name, group_id)): Params<(String, String)>) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(group) = group_in_realm(&realm.id, &group_id).await? else {
        return Ok(admin_error(404, "Group not found."));
    };

    Ok(Json(mappings_json(&realm.id, &Owner::Group(group.id)).await?).into_response())
}
