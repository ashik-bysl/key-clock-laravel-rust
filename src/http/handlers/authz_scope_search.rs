use laravel::http::NoContent;
use laravel::prelude::*;

use super::resource_server::target;
use crate::actions::authz::scopes::{scope_json, scope_named};
use crate::http::admin_error::admin_error;

#[laravel::query]
pub struct SearchQuery {
    name: Option<String>,
}

pub async fn index(
    Params((realm_name, client_uuid)): Params<(String, String)>,
    Query(params): Query<SearchQuery>,
) -> laravel::Result<Response> {
    let (_, _, server) = match target(&realm_name, &client_uuid).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    let Some(name) = params.name.filter(|name| !name.is_empty() && !name.contains('\0')) else {
        return Ok(admin_error(400, "The name is required."));
    };

    match scope_named(&server.id, &name).await? {
        Some(scope) => Ok(Json(scope_json(&scope)).into_response()),
        None => Ok(NoContent.into_response()),
    }
}
