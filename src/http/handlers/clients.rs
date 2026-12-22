use laravel::prelude::*;

use crate::actions::clients::lookup::client_in_realm;
use crate::actions::clients::representation::client_json;
use crate::actions::clients::search::{self, ClientFilter};
use crate::actions::realms::lifecycle::realm_by_name;
use crate::http::admin_error::admin_error;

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
