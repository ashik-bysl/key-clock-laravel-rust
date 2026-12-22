use laravel::db::{self, col};
use serde_json::{Map, Value, json};

use crate::models::Client;

pub async fn client_json(client: &Client) -> laravel::Result<Value> {
    let confidential = !client.public_client && !client.bearer_only;
    let mut out = Map::new();

    out.insert("id".to_string(), json!(client.id));
    out.insert("clientId".to_string(), json!(client.client_id));
    out.insert("name".to_string(), json!(client.name));
    out.insert("description".to_string(), json!(client.description));
    out.insert("rootUrl".to_string(), json!(client.root_url));
    out.insert("baseUrl".to_string(), json!(client.base_url));
    out.insert("adminUrl".to_string(), json!(client.management_url));
    out.insert("protocol".to_string(), json!(client.protocol));
    out.insert(
        "clientAuthenticatorType".to_string(),
        json!(client.client_authenticator_type),
    );
    out.insert("notBefore".to_string(), json!(client.not_before));
    out.insert(
        "nodeReRegistrationTimeout".to_string(),
        json!(client.node_rereg_timeout),
    );
    out.insert(
        "secret".to_string(),
        json!(client.secret.as_ref().filter(|_| confidential)),
    );
    out.retain(|_, value| !value.is_null());

    for (key, flag) in [
        ("enabled", client.enabled),
        ("alwaysDisplayInConsole", client.always_display_in_console),
        ("bearerOnly", client.bearer_only),
        ("consentRequired", client.consent_required),
        ("standardFlowEnabled", client.standard_flow_enabled),
        ("implicitFlowEnabled", client.implicit_flow_enabled),
        ("directAccessGrantsEnabled", client.direct_access_grants_enabled),
        ("serviceAccountsEnabled", client.service_accounts_enabled),
        ("publicClient", client.public_client),
        ("frontchannelLogout", client.frontchannel_logout),
        ("fullScopeAllowed", client.full_scope_allowed),
        ("surrogateAuthRequired", client.surrogate_auth_required),
    ] {
        out.insert(key.to_string(), json!(flag));
    }

    out.insert(
        "redirectUris".to_string(),
        json!(values_of("redirect_uris", &client.id).await?),
    );
    out.insert(
        "webOrigins".to_string(),
        json!(values_of("web_origins", &client.id).await?),
    );
    out.insert(
        "attributes".to_string(),
        Value::Object(attributes_of(&client.id).await?),
    );

    Ok(Value::Object(out))
}

async fn values_of(table: &str, client_id: &str) -> laravel::Result<Vec<String>> {
    let mut values: Vec<String> = db::table(table)
        .filter(col("client_id").eq(client_id))
        .pluck("value")
        .await?;
    values.sort();

    Ok(values)
}

pub async fn attributes_of(client_id: &str) -> laravel::Result<Map<String, Value>> {
    #[derive(db::FromRow)]
    struct Row {
        name: String,
        value: Option<String>,
    }

    let rows: Vec<Row> = db::table("client_attributes")
        .filter(col("client_id").eq(client_id))
        .order_by("name")
        .get()
        .await?;

    Ok(rows
        .into_iter()
        .filter_map(|row| Some((row.name, Value::String(row.value?))))
        .collect())
}
