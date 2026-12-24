use laravel::db::{self, col};
use serde_json::{Map, Value, json};

use crate::models::{Client, ClientScope};

const DEFAULT_PROTOCOL: &str = "openid-connect";

pub fn client_protocol(client: &Client) -> &str {
    client.protocol.as_deref().unwrap_or(DEFAULT_PROTOCOL)
}

pub fn scope_protocol(scope: &ClientScope) -> &str {
    scope.protocol.as_deref().unwrap_or(DEFAULT_PROTOCOL)
}

/// `{id, name, protocol, description}`; the description is left out when there is none.
pub fn summaries_json(scopes: &[ClientScope]) -> Vec<Value> {
    scopes
        .iter()
        .map(|scope| {
            let mut out = Map::new();

            out.insert("id".to_string(), json!(scope.id));
            out.insert("name".to_string(), json!(scope.name));
            out.insert("protocol".to_string(), json!(scope_protocol(scope)));

            if let Some(description) = scope.description.as_ref().filter(|text| !text.is_empty()) {
                out.insert("description".to_string(), json!(description));
            }

            Value::Object(out)
        })
        .collect()
}

/// The scopes the client has as default (`default = true`) or as optional, of the client's own protocol.
/// A row left behind by a protocol change stays stored but is hidden.
pub async fn assigned(client: &Client, default: bool) -> laravel::Result<Vec<ClientScope>> {
    let ids: Vec<String> = db::table("client_scope_client")
        .filter(col("client_id").eq(client.id.as_str()))
        .filter(col("default_scope").eq(default))
        .pluck("scope_id")
        .await?;

    Ok(realm_scopes(client)
        .await?
        .into_iter()
        .filter(|scope| ids.contains(&scope.id))
        .collect())
}

/// The realm's scopes of the client's protocol that the client has with neither flag.
pub async fn available(client: &Client) -> laravel::Result<Vec<ClientScope>> {
    let taken: Vec<String> = db::table("client_scope_client")
        .filter(col("client_id").eq(client.id.as_str()))
        .pluck("scope_id")
        .await?;

    Ok(realm_scopes(client)
        .await?
        .into_iter()
        .filter(|scope| !taken.contains(&scope.id))
        .collect())
}

/// Scopes of the client's realm and protocol, in the database's name order, then id.
async fn realm_scopes(client: &Client) -> laravel::Result<Vec<ClientScope>> {
    let scopes = ClientScope::query()
        .filter(ClientScope::realm_id.eq(client.realm_id.as_deref().unwrap_or_default()))
        .order_by("name")
        .order_by("id")
        .get()
        .await?;

    Ok(scopes
        .into_iter()
        .filter(|scope| scope_protocol(scope) == client_protocol(client))
        .collect())
}
