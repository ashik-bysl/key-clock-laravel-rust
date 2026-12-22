use laravel::prelude::*;

use crate::actions::groups::lookup::group_in_realm;
use crate::actions::groups::representation::group_json;
use crate::actions::groups::tree::Tree;
use crate::actions::realms::lifecycle::realm_by_name;
use crate::http::admin_error::admin_error;

pub async fn show(Params((realm_name, group_id)): Params<(String, String)>) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(group) = group_in_realm(&realm.id, &group_id).await? else {
        return Ok(admin_error(404, "Group not found."));
    };

    let tree = Tree::load(&realm.id).await?;

    Ok(Json(group_json(&group, &tree).await?).into_response())
}
