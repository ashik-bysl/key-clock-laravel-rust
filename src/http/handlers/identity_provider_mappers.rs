use laravel::http::NoContent;
use laravel::prelude::*;

use crate::actions::identity_providers::mappers::{
    MapperOutcome, create_mapper, delete_mapper, mapper_in_provider, mapper_json, mappers_json, mappers_of,
    update_mapper, validate_mapper,
};
use crate::actions::identity_providers::representation::provider_in_realm;
use crate::actions::realms::lifecycle::realm_by_name;
use crate::http::admin_body::raw_json;
use crate::http::admin_error::admin_error;
use crate::http::handlers::realms::escape_segment;
use crate::models::{IdentityProvider, Realm};

const NO_MAPPER: &str = "Identity provider mapper not found.";

/// The realm and provider a mapper route names, or the 404 to send.
async fn target(realm_name: &str, alias: &str) -> laravel::Result<Result<(Realm, IdentityProvider), Response>> {
    let Some(realm) = realm_by_name(realm_name).await? else {
        return Ok(Err(admin_error(404, "Realm not found.")));
    };

    let Some(provider) = provider_in_realm(&realm.id, alias).await? else {
        return Ok(Err(admin_error(404, "Identity provider not found.")));
    };

    Ok(Ok((realm, provider)))
}

pub async fn index(Params((realm_name, alias)): Params<(String, String)>) -> laravel::Result<Response> {
    let (realm, _) = match target(&realm_name, &alias).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    let mappers = mappers_of(&realm.id, &alias).await?;

    Ok(Json(mappers_json(&mappers).await?).into_response())
}

pub async fn show(Params((realm_name, alias, id)): Params<(String, String, String)>) -> laravel::Result<Response> {
    let (realm, _) = match target(&realm_name, &alias).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    let Some(mapper) = mapper_in_provider(&realm.id, &alias, &id).await? else {
        return Ok(admin_error(404, NO_MAPPER));
    };

    Ok(Json(mapper_json(&mapper).await?).into_response())
}

pub async fn store(
    Params((realm_name, alias)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let (realm, provider) = match target(&realm_name, &alias).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    let Some(body) = raw_json(&request) else {
        return Ok(admin_error(400, "The body must be valid JSON."));
    };

    let input = match validate_mapper(&body, provider.provider_id.as_deref().unwrap_or_default()) {
        Ok(input) => input,
        Err(message) => return Ok(admin_error(400, &message)),
    };

    match create_mapper(&realm.id, &alias, &input).await? {
        MapperOutcome::Saved(id) => Ok(String::new().with_status(201).into_response().with_header(
            "Location",
            format!(
                "{}/admin/realms/{}/identity-provider/instances/{}/mappers/{}",
                laravel::config().app.url,
                escape_segment(&realm_name),
                escape_segment(&alias),
                escape_segment(&id)
            ),
        )),
        MapperOutcome::NameUsed => Ok(admin_error(409, "Identity provider mapper already exists.")),
        MapperOutcome::NotFound => Ok(admin_error(404, "Identity provider not found.")),
    }
}

pub async fn update(
    Params((realm_name, alias, id)): Params<(String, String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let (realm, provider) = match target(&realm_name, &alias).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    if mapper_in_provider(&realm.id, &alias, &id).await?.is_none() {
        return Ok(admin_error(404, NO_MAPPER));
    }

    let Some(body) = raw_json(&request) else {
        return Ok(admin_error(400, "The body must be valid JSON."));
    };

    let input = match validate_mapper(&body, provider.provider_id.as_deref().unwrap_or_default()) {
        Ok(input) => input,
        Err(message) => return Ok(admin_error(400, &message)),
    };

    match update_mapper(&realm.id, &alias, &id, &input).await? {
        MapperOutcome::Saved(_) => Ok(NoContent.into_response()),
        MapperOutcome::NameUsed => Ok(admin_error(409, "Identity provider mapper already exists.")),
        MapperOutcome::NotFound => Ok(admin_error(404, NO_MAPPER)),
    }
}

pub async fn destroy(Params((realm_name, alias, id)): Params<(String, String, String)>) -> laravel::Result<Response> {
    let (realm, _) = match target(&realm_name, &alias).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    if !delete_mapper(&realm.id, &alias, &id).await? {
        return Ok(admin_error(404, NO_MAPPER));
    }

    Ok(NoContent.into_response())
}
