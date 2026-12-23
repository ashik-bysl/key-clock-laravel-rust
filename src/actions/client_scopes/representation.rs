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
