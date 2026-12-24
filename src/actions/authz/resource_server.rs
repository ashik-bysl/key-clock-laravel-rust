use laravel::db::{self, col, values};
use serde_json::{Value, json};

use crate::actions::clients::lookup::client_in_realm;
use crate::actions::realms::lifecycle::{lock_realm, purge};
use crate::models::{Client, ResourceServer};

const ENFORCEMENT_MODES: [&str; 3] = ["ENFORCING", "PERMISSIVE", "DISABLED"];
const DECISION_STRATEGIES: [&str; 3] = ["AFFIRMATIVE", "UNANIMOUS", "CONSENSUS"];

pub struct Settings {
    allow_remote: Option<bool>,
    enforcement: Option<i16>,
    strategy: Option<i16>,
}

pub async fn server_of(client_id: &str) -> laravel::Result<Option<ResourceServer>> {
    ResourceServer::query()
        .filter(ResourceServer::id.eq(client_id))
        .first()
        .await
}

pub async fn has_server(client_id: &str) -> laravel::Result<bool> {
    db::table("resource_server")
        .filter(col("id").eq(client_id))
        .exists()
        .await
}

/// Gives the client a resource server with the default settings; one it already has is left as it is.
pub async fn enable(client_id: &str) -> laravel::Result<()> {
    if has_server(client_id).await? {
        return Ok(());
    }

    db::table("resource_server")
        .insert(values! { id: client_id, allow_rs_remote_mgmt: false, policy_enforce_mode: 0_i16, decision_strategy: 1_i16 })
        .await?;

    Ok(())
}

/// Removes the resource server with everything under it.
pub async fn disable(client_id: &str) -> laravel::Result<()> {
    if !has_server(client_id).await? {
        return Ok(());
    }

    purge("resource_server", "id", client_id).await
}

pub fn server_json(client: &Client, server: &ResourceServer) -> Value {
    json!({
        "id": client.id,
        "clientId": client.client_id,
        "name": client.client_id,
        "allowRemoteResourceManagement": server.allow_rs_remote_mgmt,
        "policyEnforcementMode": name_of(&ENFORCEMENT_MODES, server.policy_enforce_mode, 0),
        "decisionStrategy": name_of(&DECISION_STRATEGIES, server.decision_strategy, 1),
    })
}

fn name_of(names: &[&'static str], stored: i16, default: usize) -> &'static str {
    usize::try_from(stored)
        .ok()
        .and_then(|index| names.get(index))
        .unwrap_or(&names[default])
}

pub fn parse_settings(body: &Value) -> Result<Settings, String> {
    let body = body.as_object().ok_or("The body must be a JSON object.")?;

    let allow_remote = match body.get("allowRemoteResourceManagement") {
        None | Some(Value::Null) => None,
        Some(Value::Bool(value)) => Some(*value),
        Some(_) => return Err("allowRemoteResourceManagement must be true or false.".to_string()),
    };

    let choice = |key: &str, names: &[&str]| -> Result<Option<i16>, String> {
        match body.get(key) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::String(text)) => names
                .iter()
                .position(|name| name == text)
                .map(|index| Some(index as i16))
                .ok_or_else(|| format!("Invalid value for {key}.")),
            Some(_) => Err(format!("Invalid value for {key}.")),
        }
    };

    Ok(Settings {
        allow_remote,
        enforcement: choice("policyEnforcementMode", &ENFORCEMENT_MODES)?,
        strategy: choice("decisionStrategy", &DECISION_STRATEGIES)?,
    })
}

/// Changes the settings the body carries; `false` when the client or its resource server is gone.
pub async fn update_server(realm_id: &str, client_id: &str, settings: &Settings) -> laravel::Result<bool> {
    db::transaction(async |_| {
        if !lock_realm(realm_id).await?
            || client_in_realm(realm_id, client_id).await?.is_none()
            || !has_server(client_id).await?
        {
            return Ok(false);
        }

        let row = || db::table("resource_server").filter(col("id").eq(client_id));

        if let Some(value) = settings.allow_remote {
            row().update(values! { allow_rs_remote_mgmt: value }).await?;
        }

        if let Some(value) = settings.enforcement {
            row().update(values! { policy_enforce_mode: value }).await?;
        }

        if let Some(value) = settings.strategy {
            row().update(values! { decision_strategy: value }).await?;
        }

        Ok(true)
    })
    .await
}
