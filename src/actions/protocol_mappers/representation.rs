use std::collections::HashMap;

use laravel::db::{self, col};
use serde_json::{Map, Value, json};

use super::owner::{Owner, OwnerKind};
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
