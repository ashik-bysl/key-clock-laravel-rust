use laravel::http::NoContent;
use laravel::prelude::*;
use serde_json::Value;

use crate::actions::clients::lookup::client_in_realm;
use crate::actions::realms::lifecycle::realm_by_name;
use crate::actions::roles::composites::{self, CompositeOutcome};
use crate::actions::roles::lookup::role_named;
use crate::actions::roles::representation::roles_json;
use crate::http::admin_body::raw_json;
use crate::http::admin_error::admin_error;
use crate::models::{KeycloakRole, Realm};

const MOST_ROLES: usize = 1000;

pub async fn index(Params((realm_name, role_name)): Params<(String, String)>) -> laravel::Result<Response> {
    let (_, role) = match target(&realm_name, &role_name).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    list(&role, |_| true).await
}

pub async fn store(
    Params((realm_name, role_name)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let (realm, role) = match target(&realm_name, &role_name).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    add(&realm, &role, &request).await
}

pub async fn destroy(
    Params((realm_name, role_name)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let (realm, role) = match target(&realm_name, &role_name).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    remove(&realm, &role, &request).await
}

pub async fn realm(Params((realm_name, role_name)): Params<(String, String)>) -> laravel::Result<Response> {
    let (_, role) = match target(&realm_name, &role_name).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    list(&role, |child| !child.client_role).await
}

pub async fn clients(
    Params((realm_name, role_name, client_uuid)): Params<(String, String, String)>,
) -> laravel::Result<Response> {
    let (realm, role) = match target(&realm_name, &role_name).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    of_client(&realm, &role, &client_uuid).await
}

async fn target(realm_name: &str, role_name: &str) -> laravel::Result<Result<(Realm, KeycloakRole), Response>> {
    let Some(realm) = realm_by_name(realm_name).await? else {
        return Ok(Err(admin_error(404, "Realm not found.")));
    };

    let Some(role) = role_named(&realm.id, None, role_name).await? else {
        return Ok(Err(admin_error(404, "Role not found.")));
    };

    Ok(Ok((realm, role)))
}

/// The children of `role` that pass `keep`, in brief form, ordered by name.
pub async fn list(role: &KeycloakRole, keep: impl Fn(&KeycloakRole) -> bool) -> laravel::Result<Response> {
    let children: Vec<KeycloakRole> = composites::children(&role.id).await?.into_iter().filter(keep).collect();

    Ok(Json(roles_json(&children, false).await?).into_response())
}

/// The children of `role` that belong to the client `client_uuid` of the realm.
pub async fn of_client(realm: &Realm, role: &KeycloakRole, client_uuid: &str) -> laravel::Result<Response> {
    let Some(client) = client_in_realm(&realm.id, client_uuid).await? else {
        return Ok(admin_error(404, "Client not found."));
    };

    list(role, |child| {
        child.client_role && child.client.as_deref() == Some(client.id.as_str())
    })
    .await
}

pub async fn add(realm: &Realm, role: &KeycloakRole, request: &Request) -> laravel::Result<Response> {
    let ids = match role_ids(request) {
        Ok(ids) => ids,
        Err(response) => return Ok(response),
    };

    Ok(match composites::add(realm, &role.id, &ids).await? {
        CompositeOutcome::Done => NoContent.into_response(),
        CompositeOutcome::NotFound => admin_error(404, "Role not found."),
        CompositeOutcome::Cycle => admin_error(400, "A role cannot be a composite of itself."),
    })
}

pub async fn remove(realm: &Realm, role: &KeycloakRole, request: &Request) -> laravel::Result<Response> {
    let ids = match role_ids(request) {
        Ok(ids) => ids,
        Err(response) => return Ok(response),
    };

    Ok(match composites::remove(realm, &role.id, &ids).await? {
        CompositeOutcome::NotFound => admin_error(404, "Role not found."),
        _ => NoContent.into_response(),
    })
}

/// The `id` of each role representation in the body, or the 400 to send back.
fn role_ids(request: &Request) -> Result<Vec<String>, Response> {
    let Some(Value::Array(items)) = raw_json(request) else {
        return Err(admin_error(400, "The body must be a JSON array of roles."));
    };

    if items.len() > MOST_ROLES {
        return Err(admin_error(400, &format!("At most {MOST_ROLES} roles are allowed.")));
    }

    items
        .iter()
        .map(|item| {
            item.get("id")
                .and_then(Value::as_str)
                .map(str::to_string)
                .ok_or_else(|| admin_error(400, "Every role needs an id."))
        })
        .collect()
}
