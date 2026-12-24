use laravel::http::NoContent;
use laravel::prelude::*;

use crate::actions::authz::resource_server::{parse_settings, server_json, server_of, update_server};
use crate::actions::clients::lookup::client_in_realm;
use crate::actions::realms::lifecycle::realm_by_name;
use crate::http::admin_body::raw_json;
use crate::http::admin_error::admin_error;
use crate::models::{Client, Realm, ResourceServer};

const NO_SERVER: &str = "Resource server not found.";

/// The realm, client and resource server a route names, or the 404 to send.
pub async fn target(
    realm_name: &str,
    client_uuid: &str,
) -> laravel::Result<Result<(Realm, Client, ResourceServer), Response>> {
    let Some(realm) = realm_by_name(realm_name).await? else {
        return Ok(Err(admin_error(404, "Realm not found.")));
    };

    let Some(client) = client_in_realm(&realm.id, client_uuid).await? else {
        return Ok(Err(admin_error(404, "Client not found.")));
    };

    let Some(server) = server_of(&client.id).await? else {
        return Ok(Err(admin_error(404, NO_SERVER)));
    };

    Ok(Ok((realm, client, server)))
}

pub async fn show(Params((realm_name, client_uuid)): Params<(String, String)>) -> laravel::Result<Response> {
    let (_, client, server) = match target(&realm_name, &client_uuid).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    Ok(Json(server_json(&client, &server)).into_response())
}

pub async fn update(
    Params((realm_name, client_uuid)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let (realm, client, _) = match target(&realm_name, &client_uuid).await? {
        Ok(found) => found,
        Err(response) => return Ok(response),
    };

    let Some(body) = raw_json(&request) else {
        return Ok(admin_error(400, "The body must be valid JSON."));
    };

    let settings = match parse_settings(&body) {
        Ok(settings) => settings,
        Err(message) => return Ok(admin_error(400, &message)),
    };

    if !update_server(&realm.id, &client.id, &settings).await? {
        return Ok(admin_error(404, NO_SERVER));
    }

    Ok(NoContent.into_response())
}
