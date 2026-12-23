use laravel::http::NoContent;
use laravel::prelude::*;

use crate::actions::protocol_mappers::lifecycle::{MapperOutcome, create_mapper, delete_mapper, update_mapper};
use crate::actions::protocol_mappers::owner::{OwnerKind, client_owner};
use crate::actions::protocol_mappers::representation::{
    location, mapper_in_owner, mapper_json, mappers_json, mappers_of, missing_field, validate,
};
use crate::actions::realms::lifecycle::realm_by_name;
use crate::http::admin_body::raw_json;
use crate::http::admin_error::admin_error;

pub async fn index(Params((realm_name, client_id)): Params<(String, String)>) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(owner) = client_owner(&realm.id, &client_id).await? else {
        return Ok(admin_error(404, OwnerKind::Client.missing()));
    };

    Ok(Json(mappers_json(&mappers_of(&owner, None).await?).await?).into_response())
}

pub async fn show(
    Params((realm_name, client_id, mapper_id)): Params<(String, String, String)>,
) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(owner) = client_owner(&realm.id, &client_id).await? else {
        return Ok(admin_error(404, OwnerKind::Client.missing()));
    };

    let Some(mapper) = mapper_in_owner(&owner, &mapper_id).await? else {
        return Ok(admin_error(404, "Protocol mapper not found."));
    };

    Ok(Json(mapper_json(&mapper).await?).into_response())
}

pub async fn store(
    Params((realm_name, client_id)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(owner) = client_owner(&realm.id, &client_id).await? else {
        return Ok(admin_error(404, OwnerKind::Client.missing()));
    };

    let Some(body) = raw_json(&request) else {
        return Ok(admin_error(400, "The body must be valid JSON."));
    };

    if let Err(message) = validate(&body, &owner, None) {
        return Ok(admin_error(400, &message));
    }

    let body = body.as_object().expect("validated as an object");

    if let Some(field) = missing_field(body) {
        return Ok(admin_error(400, &format!("The {field} is required.")));
    }

    match create_mapper(&realm.id, &owner, body).await? {
        MapperOutcome::Saved(id) => Ok(String::new()
            .with_status(201)
            .into_response()
            .with_header("Location", location(&realm_name, &owner, &id))),
        MapperOutcome::NameUsed => Ok(admin_error(409, "Protocol mapper exists with same name.")),
        MapperOutcome::NotFound => Ok(admin_error(404, OwnerKind::Client.missing())),
    }
}

pub async fn update(
    Params((realm_name, client_id, mapper_id)): Params<(String, String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(owner) = client_owner(&realm.id, &client_id).await? else {
        return Ok(admin_error(404, OwnerKind::Client.missing()));
    };

    let Some(mapper) = mapper_in_owner(&owner, &mapper_id).await? else {
        return Ok(admin_error(404, "Protocol mapper not found."));
    };

    let Some(body) = raw_json(&request) else {
        return Ok(admin_error(400, "The body must be valid JSON."));
    };

    if let Err(message) = validate(&body, &owner, Some(&mapper.protocol)) {
        return Ok(admin_error(400, &message));
    }

    let body = body.as_object().expect("validated as an object");

    match update_mapper(&realm.id, &owner, &mapper_id, body).await? {
        MapperOutcome::Saved(_) => Ok(NoContent.into_response()),
        MapperOutcome::NameUsed => Ok(admin_error(409, "Protocol mapper exists with same name.")),
        MapperOutcome::NotFound => Ok(admin_error(404, "Protocol mapper not found.")),
    }
}

pub async fn destroy(
    Params((realm_name, client_id, mapper_id)): Params<(String, String, String)>,
) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(owner) = client_owner(&realm.id, &client_id).await? else {
        return Ok(admin_error(404, OwnerKind::Client.missing()));
    };

    if !delete_mapper(&realm.id, &owner, &mapper_id).await? {
        return Ok(admin_error(404, "Protocol mapper not found."));
    }

    Ok(NoContent.into_response())
}
