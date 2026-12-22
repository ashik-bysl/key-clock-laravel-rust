use laravel::http::NoContent;
use laravel::prelude::*;

use crate::actions::realms::lifecycle::{realm_by_name, remove_session};
use crate::http::admin_error::admin_error;

#[laravel::query]
pub struct SessionParams {
    #[serde(rename = "isOffline")]
    #[default]
    is_offline: bool,
}

pub async fn destroy(
    Params((name, session)): Params<(String, String)>,
    Query(params): Query<SessionParams>,
) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    if !remove_session(&realm.id, &session, params.is_offline).await? {
        return Ok(admin_error(404, "Session not found."));
    }

    Ok(NoContent.into_response())
}
