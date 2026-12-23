use serde_json::{Map, Value, json};

use super::direct;
use super::owner::{Level, Owner};
use crate::actions::roles::representation::roles_json;
use crate::models::Client;

/// Direct mappings: `realmMappings` and `clientMappings` by client id; empty parts are left out.
pub async fn mappings_json(realm_id: &str, owner: &Owner) -> laravel::Result<Value> {
    let mut out = Map::new();
    let realm_roles = direct::roles(realm_id, owner, &Level::Realm).await?;

    if !realm_roles.is_empty() {
        out.insert(
            "realmMappings".to_string(),
            Value::Array(roles_json(&realm_roles, false).await?),
        );
    }

    let client_roles = direct::client_roles(owner).await?;
    let ids: Vec<String> = client_roles.iter().filter_map(|role| role.client.clone()).collect();
    let clients = Client::query()
        .filter(Client::realm_id.eq(realm_id))
        .filter(Client::id.is_in(&ids))
        .order_by("client_id")
        .order_by("id")
        .get()
        .await?;
    let mut by_client = Map::new();

    for client in clients {
        let roles: Vec<_> = client_roles
            .iter()
            .filter(|role| role.client.as_deref() == Some(client.id.as_str()))
            .cloned()
            .collect();
        let name = client.client_id.clone().unwrap_or_default();

        by_client.insert(
            name.clone(),
            json!({
                "id": client.id,
                "client": name,
                "mappings": roles_json(&roles, false).await?,
            }),
        );
    }

    if !by_client.is_empty() {
        out.insert("clientMappings".to_string(), Value::Object(by_client));
    }

    Ok(Value::Object(out))
}
