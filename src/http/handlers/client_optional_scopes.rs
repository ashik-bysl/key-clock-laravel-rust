use laravel::http::NoContent;
use laravel::prelude::*;

use crate::actions::client_scope_assignments::lifecycle::{AssignOutcome, assign, unassign};
use crate::actions::client_scope_assignments::representation::{assigned, summaries_json};
use crate::actions::clients::lookup::client_in_realm;
use crate::actions::realms::lifecycle::realm_by_name;
use crate::http::admin_error::admin_error;

pub async fn index(Params((realm_name, client_uuid)): Params<(String, String)>) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(client) = client_in_realm(&realm.id, &client_uuid).await? else {
        return Ok(admin_error(404, "Client not found."));
    };

    Ok(Json(summaries_json(&assigned(&client, false).await?)).into_response())
}

type Path = Params<(String, String, String)>;

pub async fn update(Params((realm_name, client_uuid, scope_id)): Path) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    outcome_response(assign(&realm.id, &client_uuid, &scope_id, false).await?)
}

pub async fn destroy(Params((realm_name, client_uuid, scope_id)): Path) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    outcome_response(unassign(&realm.id, &client_uuid, &scope_id, false).await?)
}

fn outcome_response(outcome: AssignOutcome) -> laravel::Result<Response> {
    Ok(match outcome {
        AssignOutcome::Done => NoContent.into_response(),
        AssignOutcome::NotFound(message) => admin_error(404, message),
        AssignOutcome::ProtocolMismatch => admin_error(400, "Protocol does not match the client."),
    })
}
