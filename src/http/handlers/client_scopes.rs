use laravel::prelude::*;

use crate::actions::client_scopes::lookup::scope_in_realm;
use crate::actions::client_scopes::representation::{scope_json, scopes_json};
use crate::actions::realms::lifecycle::realm_by_name;
use crate::http::admin_error::admin_error;
use crate::models::ClientScope;

pub async fn index(Params(realm_name): Params<String>) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let scopes = ClientScope::query()
        .filter(ClientScope::realm_id.eq(realm.id.as_str()))
        .order_by("name")
        .order_by("id")
        .get()
        .await?;

    Ok(Json(scopes_json(&scopes).await?).into_response())
}

pub async fn show(Params((realm_name, scope_id)): Params<(String, String)>) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(scope) = scope_in_realm(&realm.id, &scope_id).await? else {
        return Ok(admin_error(404, "Client scope not found."));
    };

    Ok(Json(scope_json(&scope).await?).into_response())
}
