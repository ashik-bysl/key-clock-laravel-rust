use laravel::db::{self, col};
use serde_json::{Map, Value, json};

use crate::actions::authz::resource_server::has_server;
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
        "authorizationServicesEnabled".to_string(),
        json!(has_server(&client.id).await?),
    );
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

pub const TEXT_FIELDS: [&str; 9] = [
    "name",
    "description",
    "rootUrl",
    "baseUrl",
    "adminUrl",
    "protocol",
    "clientAuthenticatorType",
    "secret",
    "clientId",
];

pub const FLAG_FIELDS: [&str; 13] = [
    "enabled",
    "alwaysDisplayInConsole",
    "bearerOnly",
    "consentRequired",
    "standardFlowEnabled",
    "implicitFlowEnabled",
    "directAccessGrantsEnabled",
    "serviceAccountsEnabled",
    "publicClient",
    "frontchannelLogout",
    "fullScopeAllowed",
    "surrogateAuthRequired",
    "authorizationServicesEnabled",
];

pub fn validate(body: &Value) -> Result<(), String> {
    let Some(body) = body.as_object() else {
        return Err("The body must be a JSON object.".to_string());
    };

    if let Some(value) = present(body, "clientId") {
        let valid = value
            .as_str()
            .map(str::trim)
            .is_some_and(|id| !id.is_empty() && id.chars().count() <= 255 && !id.chars().any(char::is_control));

        if !valid {
            return Err("Invalid clientId.".to_string());
        }
    }

    for key in TEXT_FIELDS {
        if let Some(value) = present(body, key) {
            let valid = value
                .as_str()
                .is_some_and(|text| text.chars().count() <= 255 && !text.contains('\0'));

            if !valid {
                return Err(format!("Invalid value for {key}."));
            }
        }
    }

    for key in FLAG_FIELDS {
        if present(body, key).is_some_and(|value| !value.is_boolean()) {
            return Err(format!("Invalid value for {key}."));
        }
    }

    for key in ["notBefore", "nodeReRegistrationTimeout"] {
        if present(body, key).is_some_and(|value| value.as_i64().and_then(|n| i32::try_from(n).ok()).is_none()) {
            return Err(format!("Invalid value for {key}."));
        }
    }

    for key in ["redirectUris", "webOrigins"] {
        if let Some(value) = present(body, key) {
            let valid = value.as_array().is_some_and(|items| {
                items.iter().all(|item| {
                    item.as_str()
                        .is_some_and(|text| !text.is_empty() && text.chars().count() <= 255 && !text.contains('\0'))
                })
            });

            if !valid {
                return Err(format!("Invalid value for {key}."));
            }
        }
    }

    if let Some(value) = present(body, "attributes") {
        let valid = value.as_object().is_some_and(|entries| {
            entries.iter().all(|(name, value)| {
                !name.is_empty()
                    && name.chars().count() <= 255
                    && !name.contains('\0')
                    && scalar_text(value).is_some_and(|text| !text.contains('\0'))
            })
        });

        if !valid {
            return Err("Invalid value for attributes.".to_string());
        }
    }

    Ok(())
}

pub fn present<'a>(body: &'a Map<String, Value>, key: &str) -> Option<&'a Value> {
    body.get(key).filter(|value| !value.is_null())
}

pub fn client_id_of(body: &Map<String, Value>) -> Option<String> {
    present(body, "clientId")
        .and_then(Value::as_str)
        .map(|id| id.trim().to_string())
}

pub fn scalar_text(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(flag) => Some(flag.to_string()),
        _ => None,
    }
}
