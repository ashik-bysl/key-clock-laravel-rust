use laravel::prelude::*;

use crate::actions::realms::lifecycle::realm_by_name;
use crate::actions::roles::lookup::role_named;
use crate::actions::roles::representation::{role_json, roles_json};
use crate::actions::roles::search;
use crate::http::admin_error::admin_error;

#[laravel::query]
pub struct RoleQuery {
    search: Option<String>,
    first: Option<i64>,
    max: Option<i64>,
    #[serde(rename = "briefRepresentation")]
    brief_representation: Option<bool>,
}

pub async fn index(Params(realm_name): Params<String>, Query(params): Query<RoleQuery>) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let roles = match search::find(&realm.id, None, params.search.as_deref(), params.first, params.max).await? {
        Ok(roles) => roles,
        Err(message) => return Ok(admin_error(400, &message)),
    };
    let full = params.brief_representation == Some(false);

    Ok(Json(roles_json(&roles, full).await?).into_response())
}

pub async fn show(Params((realm_name, role_name)): Params<(String, String)>) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(role) = role_named(&realm.id, None, &role_name).await? else {
        return Ok(admin_error(404, "Role not found."));
    };

    Ok(Json(role_json(&role, true).await?).into_response())
}
