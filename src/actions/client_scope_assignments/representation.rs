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

/// The scopes the client has as default (`default = true`) or as optional.
pub async fn assigned(client: &Client, default: bool) -> laravel::Result<Vec<ClientScope>> {
    let ids: Vec<String> = db::table("client_scope_client")
        .filter(col("client_id").eq(client.id.as_str()))
        .filter(col("default_scope").eq(default))
        .pluck("scope_id")
        .await?;

    let mut found = Vec::new();

    for chunk in ids.chunks(1000) {
        found.extend(
            ClientScope::query()
                .filter(ClientScope::id.is_in(chunk))
                .filter(ClientScope::realm_id.eq(client.realm_id.as_deref().unwrap_or_default()))
                .get()
                .await?,
        );
    }

    found.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.id.cmp(&b.id)));

    Ok(found)
}

/// The realm's scopes of the client's protocol that the client has with neither flag.
pub async fn available(client: &Client) -> laravel::Result<Vec<ClientScope>> {
    let taken: Vec<String> = db::table("client_scope_client")
        .filter(col("client_id").eq(client.id.as_str()))
        .pluck("scope_id")
        .await?;

    let scopes = ClientScope::query()
        .filter(ClientScope::realm_id.eq(client.realm_id.as_deref().unwrap_or_default()))
        .order_by("name")
        .order_by("id")
        .get()
        .await?;

    Ok(scopes
        .into_iter()
        .filter(|scope| scope_protocol(scope) == client_protocol(client) && !taken.contains(&scope.id))
        .collect())
}
