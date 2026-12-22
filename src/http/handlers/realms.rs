use laravel::http::NoContent;
use laravel::prelude::*;
use serde_json::Value;

use crate::actions::auth::MASTER_REALM;
use crate::actions::realms::lifecycle::{SaveOutcome, create_realm, delete_realm, realm_by_name, update_realm};
use crate::actions::realms::representation::{realm_json, validate};
use crate::http::admin_error::admin_error;
use crate::models::Realm;

#[laravel::query]
pub struct ListParams {
    #[serde(rename = "briefRepresentation")]
    #[default]
    brief_representation: bool,
}

pub async fn index(Query(params): Query<ListParams>) -> laravel::Result<Json<Vec<Value>>> {
    let realms = Realm::query().order_by(Realm::name).get().await?;
    let mut out = Vec::new();

    for realm in realms.iter().filter(|realm| realm.name.is_some()) {
        out.push(realm_json(realm, params.brief_representation).await?);
    }

    Ok(Json(out))
}

pub async fn show(Params(name): Params<String>) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    Ok(Json(realm_json(&realm, false).await?).into_response())
}

pub async fn store(request: Request) -> laravel::Result<Response> {
    let Ok(body) = request.json::<Value>() else {
        return Ok(admin_error(400, "The body must be valid JSON."));
    };

    if let Err(message) = validate(&body) {
        return Ok(admin_error(400, &message));
    }

    let Some(name) = body["realm"].as_str() else {
        return Ok(admin_error(400, "The realm name is required."));
    };

    match create_realm(name, body.as_object().expect("validated as an object")).await? {
        SaveOutcome::NameUsed => Ok(admin_error(409, &format!("Realm {name} already exists."))),
        SaveOutcome::Saved => Ok(String::new().with_status(201).into_response().with_header(
            "Location",
            format!("{}/admin/realms/{}", laravel::config().app.url, escape_segment(name)),
        )),
    }
}

pub async fn update(Params(name): Params<String>, request: Request) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Ok(body) = request.json::<Value>() else {
        return Ok(admin_error(400, "The body must be valid JSON."));
    };

    if let Err(message) = validate(&body) {
        return Ok(admin_error(400, &message));
    }

    let body = body.as_object().expect("validated as an object");

    if name == MASTER_REALM
        && body
            .get("realm")
            .and_then(Value::as_str)
            .is_some_and(|new| new != MASTER_REALM)
    {
        return Ok(admin_error(400, "The master realm cannot be renamed."));
    }

    if name == MASTER_REALM && body.get("enabled") == Some(&Value::Bool(false)) {
        return Ok(admin_error(400, "The master realm cannot be disabled."));
    }

    match update_realm(&realm, body).await? {
        SaveOutcome::NameUsed => Ok(admin_error(409, "A realm with that name already exists.")),
        SaveOutcome::Saved => Ok(NoContent.into_response()),
    }
}

pub async fn destroy(Params(name): Params<String>) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    if name == MASTER_REALM {
        return Ok(admin_error(400, "The master realm cannot be deleted."));
    }

    delete_realm(&realm.id).await?;

    Ok(NoContent.into_response())
}

pub fn escape_segment(name: &str) -> String {
    name.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => (byte as char).to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect()
}
