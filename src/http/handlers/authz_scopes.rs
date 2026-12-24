use laravel::prelude::*;

use super::resource_server::target;
use crate::actions::authz::scopes::{find, scope_in_server, scope_json};
use crate::http::admin_error::admin_error;

#[laravel::query]
pub struct ListQuery {
    name: Option<String>,
    #[serde(rename = "scopeId")]
    scope_id: Option<String>,
    first: Option<i64>,
    max: Option<i64>,
}

pub async fn index(
    Params((realm_name, client_uuid)): Params<(String, String)>,
    Query(params): Query<ListQuery>,
) -> laravel::Result<Response> {
    let (_, _, server) = match target(&realm_name, &client_uuid).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    let scopes = match find(
        &server.id,
        params.name.as_deref(),
        params.scope_id.as_deref(),
        params.first,
        params.max,
    )
    .await?
    {
        Ok(scopes) => scopes,
        Err(message) => return Ok(admin_error(400, &message)),
    };

    Ok(Json(scopes.iter().map(scope_json).collect::<Vec<_>>()).into_response())
}

pub async fn show(
    Params((realm_name, client_uuid, scope_id)): Params<(String, String, String)>,
) -> laravel::Result<Response> {
    let (_, _, server) = match target(&realm_name, &client_uuid).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    let Some(scope) = scope_in_server(&server.id, &scope_id).await? else {
        return Ok(admin_error(404, "Authorization scope not found."));
    };

    Ok(Json(scope_json(&scope)).into_response())
}
