use laravel::prelude::*;

use crate::actions::realms::lifecycle::realm_by_name;
use crate::actions::roles::lifecycle::{delete_role, update_role};
use crate::actions::roles::lookup::role_in_realm;
use crate::actions::roles::representation::role_json;
use crate::http::admin_error::admin_error;
use crate::http::handlers::realm_roles::{outcome_response, valid_body};
use crate::models::{KeycloakRole, Realm};

/// The realm and role the path names, or the 404 to send back.
async fn container(realm_name: &str, role_id: &str) -> laravel::Result<Result<(Realm, KeycloakRole), Response>> {
    let Some(realm) = realm_by_name(realm_name).await? else {
        return Ok(Err(admin_error(404, "Realm not found.")));
    };

    let Some(role) = role_in_realm(&realm.id, role_id).await? else {
        return Ok(Err(admin_error(404, "Role not found.")));
    };

    Ok(Ok((realm, role)))
}

pub async fn show(Params((realm_name, role_id)): Params<(String, String)>) -> laravel::Result<Response> {
    let (_, role) = match container(&realm_name, &role_id).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    Ok(Json(role_json(&role, true).await?).into_response())
}

pub async fn update(
    Params((realm_name, role_id)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let (realm, role) = match container(&realm_name, &role_id).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    let body = match valid_body(&request, false) {
        Ok(body) => body,
        Err(response) => return Ok(response),
    };

    outcome_response(update_role(&realm, &role.id, &body).await?, "")
}

pub async fn destroy(Params((realm_name, role_id)): Params<(String, String)>) -> laravel::Result<Response> {
    let (realm, role) = match container(&realm_name, &role_id).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    outcome_response(delete_role(&realm, &role.id).await?, "")
}
