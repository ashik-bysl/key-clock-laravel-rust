use std::collections::HashMap;

use laravel::db::{self, col};
use serde_json::{Map, Value, json};

use crate::models::{ClientScope, ProtocolMapper};

pub async fn scope_json(scope: &ClientScope) -> laravel::Result<Value> {
    scopes_json(std::slice::from_ref(scope))
        .await
        .map(|mut scopes| scopes.remove(0))
}

/// Renders scopes with one query each for attributes, mappers and mapper configs.
pub async fn scopes_json(scopes: &[ClientScope]) -> laravel::Result<Vec<Value>> {
    let ids: Vec<String> = scopes.iter().map(|scope| scope.id.clone()).collect();
    let mut attributes = attributes_for(&ids).await?;
    let mut mappers = mappers_for(&ids).await?;

    Ok(scopes
        .iter()
        .map(|scope| {
            let mut out = Map::new();

            out.insert("id".to_string(), json!(scope.id));
            out.insert("name".to_string(), json!(scope.name));
            out.insert("description".to_string(), json!(scope.description));
            out.insert("protocol".to_string(), json!(scope.protocol));
            out.insert(
                "attributes".to_string(),
                Value::Object(attributes.remove(&scope.id).unwrap_or_default()),
            );

            if let Some(found) = mappers.remove(&scope.id) {
                out.insert("protocolMappers".to_string(), Value::Array(found));
            }

            out.retain(|_, value| !value.is_null());

            Value::Object(out)
        })
        .collect())
}

pub async fn attributes_for(ids: &[String]) -> laravel::Result<HashMap<String, Map<String, Value>>> {
    #[derive(db::FromRow)]
    struct Row {
        scope_id: String,
        name: String,
        value: Option<String>,
    }

    let mut found: HashMap<String, Map<String, Value>> = HashMap::new();

    for chunk in ids.chunks(1000) {
        let rows: Vec<Row> = db::table("client_scope_attributes")
            .filter(col("scope_id").is_in(chunk))
            .order_by("name")
            .get()
            .await?;

        for row in rows {
            if let Some(value) = row.value {
                found
                    .entry(row.scope_id)
                    .or_default()
                    .insert(row.name, Value::String(value));
            }
        }
    }

    Ok(found)
}

async fn mappers_for(scope_ids: &[String]) -> laravel::Result<HashMap<String, Vec<Value>>> {
    #[derive(db::FromRow)]
    struct Config {
        protocol_mapper_id: String,
        name: String,
        value: Option<String>,
    }

    let mut mappers: Vec<ProtocolMapper> = Vec::new();

    for chunk in scope_ids.chunks(1000) {
        mappers.extend(
            ProtocolMapper::query()
                .filter(ProtocolMapper::client_scope_id.is_in(chunk))
                .order_by("name")
                .order_by("id")
                .get()
                .await?,
        );
    }

    let mapper_ids: Vec<String> = mappers.iter().map(|mapper| mapper.id.clone()).collect();
    let mut configs: HashMap<String, Map<String, Value>> = HashMap::new();

    for chunk in mapper_ids.chunks(1000) {
        let rows: Vec<Config> = db::table("protocol_mapper_config")
            .filter(col("protocol_mapper_id").is_in(chunk))
            .order_by("name")
            .get()
            .await?;

        for row in rows {
            if let Some(value) = row.value {
                configs
                    .entry(row.protocol_mapper_id)
                    .or_default()
                    .insert(row.name, Value::String(value));
            }
        }
    }

    let mut by_scope: HashMap<String, Vec<Value>> = HashMap::new();

    for mapper in mappers {
        let Some(scope_id) = mapper.client_scope_id.clone() else {
            continue;
        };

        by_scope.entry(scope_id).or_default().push(json!({
            "id": mapper.id,
            "name": mapper.name,
            "protocol": mapper.protocol,
            "protocolMapper": mapper.protocol_mapper_name,
            "consentRequired": false,
            "config": Value::Object(configs.remove(&mapper.id).unwrap_or_default()),
        }));
    }

    Ok(by_scope)
}

const MOST_ATTRIBUTES: usize = 200;
const PROTOCOLS: [&str; 2] = ["openid-connect", "saml"];

pub fn validate(body: &Value) -> Result<(), String> {
    let Some(body) = body.as_object() else {
        return Err("The body must be a JSON object.".to_string());
    };

    if let Some(value) = present(body, "name") {
        let valid = value
            .as_str()
            .map(str::trim)
            .is_some_and(|name| !name.is_empty() && name.chars().count() <= 255 && !name.chars().any(char::is_control));

        if !valid {
            return Err("Invalid name.".to_string());
        }
    }

    if let Some(value) = present(body, "protocol")
        && !value.as_str().is_some_and(|protocol| PROTOCOLS.contains(&protocol))
    {
        return Err("Unknown protocol.".to_string());
    }

    if let Some(value) = present(body, "description") {
        let valid = value
            .as_str()
            .is_some_and(|text| text.chars().count() <= 255 && !text.contains('\0'));

        if !valid {
            return Err("Invalid description.".to_string());
        }
    }

    if let Some(value) = present(body, "id") {
        let valid = value
            .as_str()
            .is_some_and(|id| !id.is_empty() && id.chars().count() <= 36 && !id.chars().any(char::is_control));

        if !valid {
            return Err("Invalid id.".to_string());
        }
    }

    if let Some(value) = present(body, "attributes") {
        let valid = value.as_object().is_some_and(|entries| {
            entries.len() <= MOST_ATTRIBUTES
                && entries.iter().all(|(name, value)| {
                    !name.is_empty()
                        && name.chars().count() <= 255
                        && !name.contains('\0')
                        && scalar_text(value).is_some_and(|text| text.chars().count() <= 2048 && !text.contains('\0'))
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

pub fn name_of(body: &Map<String, Value>) -> Option<String> {
    present(body, "name")
        .and_then(Value::as_str)
        .map(|name| name.trim().to_string())
}

pub fn scalar_text(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(flag) => Some(flag.to_string()),
        _ => None,
    }
}
