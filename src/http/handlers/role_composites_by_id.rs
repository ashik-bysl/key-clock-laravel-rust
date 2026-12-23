use laravel::prelude::*;

use crate::actions::groups::search::page;
use crate::actions::realms::lifecycle::realm_by_name;
use crate::actions::roles::composites;
use crate::actions::roles::lookup::role_in_realm;
use crate::actions::roles::representation::roles_json;
use crate::http::admin_error::admin_error;
use crate::http::handlers::realm_role_composites::{add, list, of_client, remove};
use crate::models::{KeycloakRole, Realm};

#[laravel::query]
pub struct CompositeQuery {
    search: Option<String>,
    first: Option<i64>,
    max: Option<i64>,
}

pub async fn index(
    Params((realm_name, role_id)): Params<(String, String)>,
    Query(params): Query<CompositeQuery>,
) -> laravel::Result<Response> {
    let (_, role) = match target(&realm_name, &role_id).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    let (first, max) = page(params.first, params.max);
    let search = params.search.as_deref().map(str::to_lowercase);
    let children: Vec<KeycloakRole> = composites::children(&role.id)
        .await?
        .into_iter()
        .filter(|child| {
            search.as_deref().is_none_or(|search| {
                child
                    .name
                    .as_deref()
                    .is_some_and(|name| name.to_lowercase().contains(search))
            })
        })
        .skip(first)
        .take(max)
        .collect();

    Ok(Json(roles_json(&children, false).await?).into_response())
}

pub async fn store(
    Params((realm_name, role_id)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let (realm, role) = match target(&realm_name, &role_id).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    add(&realm, &role, &request).await
}

pub async fn destroy(
    Params((realm_name, role_id)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let (realm, role) = match target(&realm_name, &role_id).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    remove(&realm, &role, &request).await
}

pub async fn realm(Params((realm_name, role_id)): Params<(String, String)>) -> laravel::Result<Response> {
    let (_, role) = match target(&realm_name, &role_id).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    list(&role, |child| !child.client_role).await
}

pub async fn clients(
    Params((realm_name, role_id, client_uuid)): Params<(String, String, String)>,
) -> laravel::Result<Response> {
    let (realm, role) = match target(&realm_name, &role_id).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    of_client(&realm, &role, &client_uuid).await
}

async fn target(realm_name: &str, role_id: &str) -> laravel::Result<Result<(Realm, KeycloakRole), Response>> {
    let Some(realm) = realm_by_name(realm_name).await? else {
        return Ok(Err(admin_error(404, "Realm not found.")));
    };

    let Some(role) = role_in_realm(&realm.id, role_id).await? else {
        return Ok(Err(admin_error(404, "Role not found.")));
    };

    Ok(Ok((realm, role)))
}
