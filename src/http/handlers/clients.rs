use laravel::http::NoContent;
use laravel::prelude::*;

use crate::actions::auth::MASTER_REALM;
use crate::actions::clients::lifecycle::{ClientOutcome, create_client, delete_client, update_client};
use crate::actions::clients::lookup::client_in_realm;
use crate::actions::clients::representation::{client_id_of, client_json, validate};
use crate::actions::clients::search::{self, ClientFilter};
use crate::actions::realms::lifecycle::realm_by_name;
use crate::http::admin_body::raw_json;
use crate::http::admin_error::admin_error;
use crate::http::handlers::realms::escape_segment;

const ADMIN_CLIENT: &str = "admin-cli";

pub async fn show(Params((realm_name, client_uuid)): Params<(String, String)>) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(client) = client_in_realm(&realm.id, &client_uuid).await? else {
        return Ok(admin_error(404, "Client not found."));
    };

    Ok(Json(client_json(&client).await?).into_response())
}

#[laravel::query]
pub struct ClientQuery {
    #[serde(rename = "clientId")]
    client_id: Option<String>,
    #[default]
    search: bool,
    q: Option<String>,
    first: Option<i64>,
    max: Option<i64>,
    #[serde(rename = "viewableOnly")]
    #[default]
    viewable_only: bool,
}

pub async fn index(Params(realm_name): Params<String>, Query(params): Query<ClientQuery>) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let filter = ClientFilter {
        client_id: params.client_id,
        search: params.search,
        q: params.q,
    };
    let clients = match search::find(&realm.id, &filter, params.first, params.max).await? {
        Ok(clients) => clients,
        Err(message) => return Ok(admin_error(400, &message)),
    };
    let mut out = Vec::new();

    for client in &clients {
        out.push(client_json(client).await?);
    }

    Ok(Json(out).into_response())
}

pub async fn store(Params(realm_name): Params<String>, request: Request) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(body) = raw_json(&request) else {
        return Ok(admin_error(400, "The body must be valid JSON."));
    };

    if let Err(message) = validate(&body) {
        return Ok(admin_error(400, &message));
    }

    let body = body.as_object().expect("validated as an object");

    if client_id_of(body).is_none() {
        return Ok(admin_error(400, "The clientId is required."));
    }

    match create_client(&realm, body).await? {
        ClientOutcome::Saved(id) => Ok(String::new().with_status(201).into_response().with_header(
            "Location",
            format!(
                "{}/admin/realms/{}/clients/{id}",
                laravel::config().app.url,
                escape_segment(&realm_name)
            ),
        )),
        ClientOutcome::IdUsed => Ok(admin_error(409, "Client already exists.")),
    }
}

pub async fn update(
    Params((realm_name, client_uuid)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(client) = client_in_realm(&realm.id, &client_uuid).await? else {
        return Ok(admin_error(404, "Client not found."));
    };

    let Some(body) = raw_json(&request) else {
        return Ok(admin_error(400, "The body must be valid JSON."));
    };

    if let Err(message) = validate(&body) {
        return Ok(admin_error(400, &message));
    }

    match update_client(&realm, &client, body.as_object().expect("validated as an object")).await? {
        ClientOutcome::Saved(_) => Ok(NoContent.into_response()),
        ClientOutcome::IdUsed => Ok(admin_error(409, "Client already exists.")),
    }
}

pub async fn destroy(Params((realm_name, client_uuid)): Params<(String, String)>) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(client) = client_in_realm(&realm.id, &client_uuid).await? else {
        return Ok(admin_error(404, "Client not found."));
    };

    if realm.name.as_deref() == Some(MASTER_REALM) && client.client_id.as_deref() == Some(ADMIN_CLIENT) {
        return Ok(admin_error(400, "Cannot delete the admin console client."));
    }

    delete_client(&client.id).await?;

    Ok(NoContent.into_response())
}
