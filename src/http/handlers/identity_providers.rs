use laravel::http::NoContent;
use laravel::prelude::*;

use crate::actions::identity_providers::lifecycle::{
    ProviderOutcome, create_provider, delete_provider, update_provider,
};
use crate::actions::identity_providers::representation::{
    find, provider_in_realm, provider_json, providers_json, validate_provider,
};
use crate::actions::realms::lifecycle::realm_by_name;
use crate::http::admin_body::raw_json;
use crate::http::admin_error::admin_error;
use crate::http::handlers::realms::escape_segment;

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
    let brief = params.brief_representation == Some(true);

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

pub async fn store(Params(realm_name): Params<String>, request: Request) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(body) = raw_json(&request) else {
        return Ok(admin_error(400, "The body must be valid JSON."));
    };

    let input = match validate_provider(&body, None) {
        Ok(input) => input,
        Err(message) => return Ok(admin_error(400, &message)),
    };

    match create_provider(&realm.id, &input).await? {
        ProviderOutcome::Saved(alias) => Ok(String::new().with_status(201).into_response().with_header(
            "Location",
            format!(
                "{}/admin/realms/{}/identity-provider/instances/{}",
                laravel::config().app.url,
                escape_segment(&realm_name),
                escape_segment(&alias)
            ),
        )),
        ProviderOutcome::AliasUsed => Ok(admin_error(409, "Identity provider already exists.")),
        ProviderOutcome::SecretNeeded => unreachable!("only an update can keep a stored secret"),
        ProviderOutcome::NotFound => Ok(admin_error(404, "Realm not found.")),
    }
}

pub async fn update(
    Params((realm_name, alias)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(provider) = provider_in_realm(&realm.id, &alias).await? else {
        return Ok(admin_error(404, "Identity provider not found."));
    };

    let Some(body) = raw_json(&request) else {
        return Ok(admin_error(400, "The body must be valid JSON."));
    };

    let input = match validate_provider(&body, provider.provider_id.as_deref()) {
        Ok(input) => input,
        Err(message) => return Ok(admin_error(400, &message)),
    };

    match update_provider(&realm.id, &alias, &input).await? {
        ProviderOutcome::Saved(_) => Ok(NoContent.into_response()),
        ProviderOutcome::AliasUsed => Ok(admin_error(409, "Identity provider already exists.")),
        ProviderOutcome::SecretNeeded => Ok(admin_error(
            400,
            "The secret must be entered again when connection settings change.",
        )),
        ProviderOutcome::NotFound => Ok(admin_error(404, "Identity provider not found.")),
    }
}

pub async fn destroy(Params((realm_name, alias)): Params<(String, String)>) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    if !delete_provider(&realm.id, &alias).await? {
        return Ok(admin_error(404, "Identity provider not found."));
    }

    Ok(NoContent.into_response())
}
