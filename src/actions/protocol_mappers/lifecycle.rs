use laravel::db::{self, col, values};
use laravel::model::create;
use serde_json::{Map, Value};

use super::owner::{Owner, OwnerKind, find_owner};
use super::representation::mapper_in_owner;
use super::representation::{name_of, present, scalar_text};
use crate::actions::realms::lifecycle::{lock_realm, purge};
use crate::models::ProtocolMapper;

pub enum MapperOutcome {
    Saved(String),
    NameUsed,
    NotFound,
}

pub async fn create_mapper(realm_id: &str, owner: &Owner, body: &Map<String, Value>) -> laravel::Result<MapperOutcome> {
    create_mappers(realm_id, owner, std::slice::from_ref(body)).await
}

/// Creates every mapper or none. `Saved` carries the id of the last one.
pub async fn create_mappers(
    realm_id: &str,
    owner: &Owner,
    bodies: &[Map<String, Value>],
) -> laravel::Result<MapperOutcome> {
    db::transaction(async |_| {
        if !lock_realm(realm_id).await? || find_owner(realm_id, owner.kind, &owner.id).await?.is_none() {
            return Ok(MapperOutcome::NotFound);
        }

        let mut used: Vec<String> = db::table("protocol_mapper")
            .filter(col(owner.kind.column()).eq(owner.id.as_str()))
            .pluck("name")
            .await?;
        let mut names = Vec::new();

        for body in bodies {
            let name = name_of(body).expect("validated and required");

            if used.contains(&name) {
                return Ok(MapperOutcome::NameUsed);
            }

            used.push(name.clone());
            names.push(name);
        }

        let mut last = String::new();

        for (body, name) in bodies.iter().zip(&names) {
            last = insert_mapper(owner, name, body).await?;
        }

        Ok(MapperOutcome::Saved(last))
    })
    .await
}

async fn insert_mapper(owner: &Owner, name: &str, body: &Map<String, Value>) -> laravel::Result<String> {
    let id = uuid::Uuid::new_v4().to_string();
    let (client_id, client_scope_id) = match owner.kind {
        OwnerKind::Client => (Some(owner.id.clone()), None),
        OwnerKind::Scope => (None, Some(owner.id.clone())),
    };

    create!(ProtocolMapper {
        id: id.clone(),
        name: name.to_string(),
        protocol: present(body, "protocol")
            .and_then(Value::as_str)
            .unwrap_or(&owner.protocol)
            .to_string(),
        protocol_mapper_name: present(body, "protocolMapper")
            .and_then(Value::as_str)
            .expect("validated and required")
            .to_string(),
        client_id: client_id,
        client_scope_id: client_scope_id
    })
    .await?;

    if let Some(Value::Object(config)) = present(body, "config") {
        replace_config(&id, config).await?;
    }

    Ok(id)
}

pub async fn update_mapper(
    realm_id: &str,
    owner: &Owner,
    mapper_id: &str,
    body: &Map<String, Value>,
) -> laravel::Result<MapperOutcome> {
    db::transaction(async |_| {
        if !lock_realm(realm_id).await? || find_owner(realm_id, owner.kind, &owner.id).await?.is_none() {
            return Ok(MapperOutcome::NotFound);
        }

        if mapper_in_owner(owner, mapper_id).await?.is_none() {
            return Ok(MapperOutcome::NotFound);
        }

        let row = || db::table("protocol_mapper").filter(col("id").eq(mapper_id));

        if let Some(name) = name_of(body) {
            let taken = db::table("protocol_mapper")
                .filter(col(owner.kind.column()).eq(owner.id.as_str()))
                .filter(col("name").eq(name.as_str()))
                .filter(col("id").ne(mapper_id))
                .exists()
                .await?;

            if taken {
                return Ok(MapperOutcome::NameUsed);
            }

            row().update(values! { name: name }).await?;
        }

        if let Some(kind) = present(body, "protocolMapper").and_then(Value::as_str) {
            row().update(values! { protocol_mapper_name: kind }).await?;
        }

        if let Some(protocol) = present(body, "protocol").and_then(Value::as_str) {
            row().update(values! { protocol: protocol }).await?;
        }

        if let Some(Value::Object(config)) = present(body, "config") {
            replace_config(mapper_id, config).await?;
        }

        Ok(MapperOutcome::Saved(mapper_id.to_string()))
    })
    .await
}

pub async fn delete_mapper(realm_id: &str, owner: &Owner, mapper_id: &str) -> laravel::Result<bool> {
    db::transaction(async |_| {
        if !lock_realm(realm_id).await? || find_owner(realm_id, owner.kind, &owner.id).await?.is_none() {
            return Ok(false);
        }

        if mapper_in_owner(owner, mapper_id).await?.is_none() {
            return Ok(false);
        }

        purge("protocol_mapper", "id", mapper_id).await?;

        Ok(true)
    })
    .await
}

/// Replaces the whole config map of a mapper.
pub async fn replace_config(mapper_id: &str, config: &Map<String, Value>) -> laravel::Result<()> {
    db::table("protocol_mapper_config")
        .filter(col("protocol_mapper_id").eq(mapper_id))
        .delete()
        .await?;

    for (name, value) in config {
        let Some(text) = scalar_text(value) else { continue };

        db::table("protocol_mapper_config")
            .insert(values! { protocol_mapper_id: mapper_id, name: name.as_str(), value: text })
            .await?;
    }

    Ok(())
}
