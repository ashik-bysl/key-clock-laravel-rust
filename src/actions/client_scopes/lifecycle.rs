use laravel::db::{self, col, values};
use laravel::model::create;
use serde_json::{Map, Value};

use super::lookup::scope_in_realm;
use super::representation::{name_of, present, scalar_text};
use crate::actions::realms::lifecycle::{lock_realm, purge};
use crate::models::{ClientScope, Realm};

pub enum ScopeOutcome {
    Saved(String),
    NameUsed,
    NotFound,
}

pub async fn create_scope(realm: &Realm, body: &Map<String, Value>) -> laravel::Result<ScopeOutcome> {
    let name = name_of(body).expect("validated and required");
    let saved = db::transaction(async |_| {
        if !lock_realm(&realm.id).await? {
            return Ok(ScopeOutcome::NotFound);
        }

        if name_taken(&realm.id, &name, None).await? {
            return Ok(ScopeOutcome::NameUsed);
        }

        let id = match present(body, "id").and_then(Value::as_str) {
            Some(id) => id.to_string(),
            None => uuid::Uuid::new_v4().to_string(),
        };

        if ClientScope::first_where(ClientScope::id.eq(id.as_str()))
            .await?
            .is_some()
        {
            return Ok(ScopeOutcome::NameUsed);
        }

        create!(ClientScope {
            id: id.clone(),
            name: name.clone(),
            realm_id: realm.id.clone(),
            description: present(body, "description")
                .and_then(Value::as_str)
                .filter(|text| !text.is_empty())
                .map(str::to_string),
            protocol: present(body, "protocol")
                .and_then(Value::as_str)
                .unwrap_or("openid-connect")
                .to_string()
        })
        .await?;

        if let Some(Value::Object(attributes)) = present(body, "attributes") {
            replace_attributes(&id, attributes).await?;
        }

        Ok(ScopeOutcome::Saved(id))
    })
    .await;

    match saved {
        Err(error) if db::is_unique_violation(&error) => Ok(ScopeOutcome::NameUsed),
        other => other,
    }
}

pub async fn update_scope(realm: &Realm, scope_id: &str, body: &Map<String, Value>) -> laravel::Result<ScopeOutcome> {
    let saved = db::transaction(async |_| {
        if !lock_realm(&realm.id).await? {
            return Ok(ScopeOutcome::NotFound);
        }

        if scope_in_realm(&realm.id, scope_id).await?.is_none() {
            return Ok(ScopeOutcome::NotFound);
        }

        let row = || db::table("client_scope").filter(col("id").eq(scope_id));

        if let Some(name) = name_of(body) {
            if name_taken(&realm.id, &name, Some(scope_id)).await? {
                return Ok(ScopeOutcome::NameUsed);
            }

            row().update(values! { name: name }).await?;
        }

        if let Some(protocol) = present(body, "protocol").and_then(Value::as_str) {
            row().update(values! { protocol: protocol }).await?;
        }

        if let Some(text) = present(body, "description").and_then(Value::as_str) {
            let value = Some(text.to_string()).filter(|text| !text.is_empty());
            row().update(values! { description: value }).await?;
        }

        if let Some(Value::Object(attributes)) = present(body, "attributes") {
            replace_attributes(scope_id, attributes).await?;
        }

        Ok(ScopeOutcome::Saved(scope_id.to_string()))
    })
    .await;

    match saved {
        Err(error) if db::is_unique_violation(&error) => Ok(ScopeOutcome::NameUsed),
        other => other,
    }
}

pub async fn delete_scope(realm_id: &str, scope_id: &str) -> laravel::Result<bool> {
    db::transaction(async |_| {
        if !lock_realm(realm_id).await? {
            return Ok(false);
        }

        if scope_in_realm(realm_id, scope_id).await?.is_none() {
            return Ok(false);
        }

        purge("client_scope", "id", scope_id).await?;

        Ok(true)
    })
    .await
}

pub async fn name_taken(realm_id: &str, name: &str, own_id: Option<&str>) -> laravel::Result<bool> {
    let mut query = db::table("client_scope")
        .filter(col("realm_id").eq(realm_id))
        .filter(col("name").eq(name));

    if let Some(id) = own_id {
        query = query.filter(col("id").ne(id));
    }

    query.exists().await
}

/// Replaces the whole attribute map of a scope.
pub async fn replace_attributes(scope_id: &str, attributes: &Map<String, Value>) -> laravel::Result<()> {
    db::table("client_scope_attributes")
        .filter(col("scope_id").eq(scope_id))
        .delete()
        .await?;

    for (name, value) in attributes {
        let Some(text) = scalar_text(value) else { continue };

        db::table("client_scope_attributes")
            .insert(values! { scope_id: scope_id, name: name.as_str(), value: text })
            .await?;
    }

    Ok(())
}
