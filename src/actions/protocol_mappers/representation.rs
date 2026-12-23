use std::collections::HashMap;

use laravel::db::{self, col};
use serde_json::{Map, Value, json};

use super::owner::{Owner, OwnerKind};
use crate::http::handlers::realms::escape_segment;
use crate::models::ProtocolMapper;

pub async fn mapper_json(mapper: &ProtocolMapper) -> laravel::Result<Value> {
    mappers_json(std::slice::from_ref(mapper))
        .await
        .map(|mut mappers| mappers.remove(0))
}

/// Renders mappers in the given order, with one query for all their configs.
pub async fn mappers_json(mappers: &[ProtocolMapper]) -> laravel::Result<Vec<Value>> {
    #[derive(db::FromRow)]
    struct Config {
        protocol_mapper_id: String,
        name: String,
        value: Option<String>,
    }

    let ids: Vec<String> = mappers.iter().map(|mapper| mapper.id.clone()).collect();
    let mut configs: HashMap<String, Map<String, Value>> = HashMap::new();

    for chunk in ids.chunks(1000) {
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

    Ok(mappers
        .iter()
        .map(|mapper| {
            json!({
                "id": mapper.id,
                "name": mapper.name,
                "protocol": mapper.protocol,
                "protocolMapper": mapper.protocol_mapper_name,
                "consentRequired": false,
                "config": Value::Object(configs.remove(&mapper.id).unwrap_or_default()),
            })
        })
        .collect())
}

/// The mappers of the given clients or scopes, rendered and grouped by owner id.
pub async fn mappers_by_owner(kind: OwnerKind, owner_ids: &[String]) -> laravel::Result<HashMap<String, Vec<Value>>> {
    let mut mappers: Vec<ProtocolMapper> = Vec::new();

    for chunk in owner_ids.chunks(1000) {
        mappers.extend(
            ProtocolMapper::query()
                .filter(col(kind.column()).is_in(chunk))
                .order_by("name")
                .order_by("id")
                .get()
                .await?,
        );
    }

    let rendered = mappers_json(&mappers).await?;
    let mut by_owner: HashMap<String, Vec<Value>> = HashMap::new();

    for (mapper, value) in mappers.into_iter().zip(rendered) {
        let owner_id = match kind {
            OwnerKind::Client => mapper.client_id,
            OwnerKind::Scope => mapper.client_scope_id,
        };

        if let Some(owner_id) = owner_id {
            by_owner.entry(owner_id).or_default().push(value);
        }
    }

    Ok(by_owner)
}

pub async fn mappers_of(owner: &Owner, protocol: Option<&str>) -> laravel::Result<Vec<ProtocolMapper>> {
    if protocol.is_some_and(|protocol| protocol.contains('\0')) {
        return Ok(Vec::new());
    }

    let mut query = ProtocolMapper::query().filter(col(owner.kind.column()).eq(owner.id.as_str()));

    if let Some(protocol) = protocol {
        query = query.filter(ProtocolMapper::protocol.eq(protocol));
    }

    query.order_by("name").order_by("id").get().await
}

pub async fn mapper_in_owner(owner: &Owner, mapper_id: &str) -> laravel::Result<Option<ProtocolMapper>> {
    if mapper_id.contains('\0') {
        return Ok(None);
    }

    ProtocolMapper::query()
        .filter(ProtocolMapper::id.eq(mapper_id))
        .filter(col(owner.kind.column()).eq(owner.id.as_str()))
        .first()
        .await
}

const MOST_CONFIG_ENTRIES: usize = 200;
const PROTOCOLS: [&str; 2] = ["openid-connect", "saml"];

/// `stored` is the protocol of the mapper being updated, which stays valid when the owner has since changed protocol.
pub fn validate(body: &Value, owner: &Owner, stored: Option<&str>) -> Result<(), String> {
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

    if let Some(value) = present(body, "protocolMapper") {
        let valid = value
            .as_str()
            .is_some_and(|name| !name.is_empty() && name.chars().count() <= 255 && !name.chars().any(char::is_control));

        if !valid {
            return Err("Invalid protocolMapper.".to_string());
        }
    }

    if let Some(value) = present(body, "protocol") {
        let Some(protocol) = value.as_str() else {
            return Err("Unknown protocol.".to_string());
        };

        if protocol != owner.protocol && Some(protocol) != stored {
            return Err(if PROTOCOLS.contains(&protocol) {
                "Protocol does not match the owner."
            } else {
                "Unknown protocol."
            }
            .to_string());
        }
    }

    if let Some(value) = present(body, "config") {
        let valid = value.as_object().is_some_and(|entries| {
            entries.len() <= MOST_CONFIG_ENTRIES
                && entries.iter().all(|(name, value)| {
                    !name.is_empty()
                        && name.chars().count() <= 255
                        && !name.contains('\0')
                        && scalar_text(value).is_some_and(|text| text.chars().count() <= 2048 && !text.contains('\0'))
                })
        });

        if !valid {
            return Err("Invalid value for config.".to_string());
        }
    }

    Ok(())
}

/// The first required field a create body lacks.
pub fn missing_field(body: &Map<String, Value>) -> Option<&'static str> {
    ["name", "protocolMapper"]
        .into_iter()
        .find(|key| present(body, key).is_none())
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

pub fn location(realm_name: &str, owner: &Owner, mapper_id: &str) -> String {
    let family = match owner.kind {
        OwnerKind::Client => "clients",
        OwnerKind::Scope => "client-scopes",
    };

    format!(
        "{}/admin/realms/{}/{family}/{}/protocol-mappers/models/{}",
        laravel::config().app.url,
        escape_segment(realm_name),
        escape_segment(&owner.id),
        escape_segment(mapper_id)
    )
}
