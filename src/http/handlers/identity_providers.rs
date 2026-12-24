use laravel::prelude::*;

use crate::actions::identity_providers::representation::{find, provider_in_realm, provider_json, providers_json};
use crate::actions::realms::lifecycle::realm_by_name;
use crate::http::admin_error::admin_error;

#[laravel::query]
pub struct ListQuery {
    search: Option<String>,
    #[serde(rename = "type")]
    provider_type: Option<String>,
    first: Option<i64>,
    max: Option<i64>,
    #[serde(rename = "briefRepresentation")]
    brief_representation: Option<bool>,
}

pub async fn index(Params(realm_name): Params<String>, Query(params): Query<ListQuery>) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let providers = match find(
        &realm.id,
        params.search.as_deref(),
        params.provider_type.as_deref(),
        params.first,
        params.max,
    )
    .await?
    {
        Ok(providers) => providers,
        Err(message) => return Ok(admin_error(400, &message)),
    };
    let brief = params.brief_representation != Some(false);

    Ok(Json(providers_json(&providers, brief).await?).into_response())
}

pub async fn show(Params((realm_name, alias)): Params<(String, String)>) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(provider) = provider_in_realm(&realm.id, &alias).await? else {
        return Ok(admin_error(404, "Identity provider not found."));
    };

    Ok(Json(provider_json(&provider, false).await?).into_response())
}
