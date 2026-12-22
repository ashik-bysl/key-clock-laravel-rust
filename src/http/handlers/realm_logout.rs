use laravel::prelude::*;
use serde_json::json;

use crate::actions::realms::lifecycle::{purge_sessions, realm_by_name};
use crate::http::admin_error::admin_error;

pub async fn store(Params(name): Params<String>) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    purge_sessions(&realm.id).await?;

    Ok(Json(json!({})).into_response())
}
