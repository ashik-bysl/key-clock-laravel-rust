use laravel::db::{self, col, values};
use laravel::model::create;
use serde_json::{Map, Value, json};

use super::resource_server::has_server;
use crate::actions::clients::lookup::client_in_realm;
use crate::actions::groups::search::page;
use crate::actions::realms::lifecycle::lock_realm;
use crate::models::ResourceServerScope;

const LONGEST: usize = 255;

pub enum ScopeOutcome {
    Saved(ResourceServerScope),
    NameUsed,
    NoServer,
    NoScope,
}

pub struct ScopeInput {
    name: String,
    icon_uri: Option<String>,
    display_name: Option<String>,
}

pub async fn scope_in_server(server_id: &str, scope_id: &str) -> laravel::Result<Option<ResourceServerScope>> {
    if scope_id.contains('\0') {
        return Ok(None);
    }

    ResourceServerScope::query()
        .filter(ResourceServerScope::resource_server_id.eq(server_id))
        .filter(ResourceServerScope::id.eq(scope_id))
        .first()
        .await
}

/// `{id, name, iconUri, displayName}`, leaving out what is empty.
pub fn scope_json(scope: &ResourceServerScope) -> Value {
    let mut out = Map::new();

    out.insert("id".to_string(), json!(scope.id));
    out.insert("name".to_string(), json!(scope.name));

    for (key, value) in [("iconUri", &scope.icon_uri), ("displayName", &scope.display_name)] {
        if let Some(text) = value.as_ref().filter(|text| !text.is_empty()) {
            out.insert(key.to_string(), json!(text));
        }
    }

    Value::Object(out)
}

/// The scopes of the resource server ordered by name then id; `name` is a case-insensitive substring.
pub async fn find(
    server_id: &str,
    name: Option<&str>,
    scope_id: Option<&str>,
    first: Option<i64>,
    max: Option<i64>,
) -> laravel::Result<Result<Vec<ResourceServerScope>, String>> {
    if [name, scope_id].iter().flatten().any(|text| text.contains('\0')) {
        return Ok(Err("Filter values cannot contain NUL.".to_string()));
    }

    let mut query = ResourceServerScope::query().filter(ResourceServerScope::resource_server_id.eq(server_id));

    if let Some(name) = name.filter(|name| !name.is_empty()) {
        query = query.filter(col("name").contains(name));
    }

    if let Some(scope_id) = scope_id.filter(|id| !id.is_empty()) {
        query = query.filter(ResourceServerScope::id.eq(scope_id));
    }

    let (first, max) = page(first, max);

    Ok(Ok(query
        .order_by("name")
        .order_by("id")
        .offset(first as u64)
        .limit(max as u64)
        .get()
        .await?))
}

/// The scope whose name is exactly `name`.
pub async fn scope_named(server_id: &str, name: &str) -> laravel::Result<Option<ResourceServerScope>> {
    ResourceServerScope::query()
        .filter(ResourceServerScope::resource_server_id.eq(server_id))
        .filter(ResourceServerScope::name.eq(name))
        .first()
        .await
}

pub fn validate_scope(body: &Value) -> Result<ScopeInput, String> {
    let body = body.as_object().ok_or("The body must be a JSON object.")?;

    let text = |key: &str| -> Result<Option<String>, String> {
        match body.get(key) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::String(text)) if text.chars().count() <= LONGEST && !text.contains('\0') => {
                Ok(Some(text.clone()).filter(|text| !text.is_empty()))
            }
            Some(_) => Err(format!("{key} must be text of at most 255 characters.")),
        }
    };

    let name = text("name")?.ok_or("The name is required.")?;

    Ok(ScopeInput {
        name,
        icon_uri: text("iconUri")?,
        display_name: text("displayName")?,
    })
}

pub async fn create_scope(realm_id: &str, client_id: &str, input: &ScopeInput) -> laravel::Result<ScopeOutcome> {
    db::transaction(async |_| {
        if !server_exists(realm_id, client_id).await? {
            return Ok(ScopeOutcome::NoServer);
        }

        if name_taken(client_id, &input.name, None).await? {
            return Ok(ScopeOutcome::NameUsed);
        }

        let scope = create!(ResourceServerScope {
            id: uuid::Uuid::new_v4().to_string(),
            name: input.name.as_str(),
            icon_uri: input.icon_uri.as_deref(),
            resource_server_id: client_id,
            display_name: input.display_name.as_deref()
        })
        .await?;

        Ok(ScopeOutcome::Saved(scope))
    })
    .await
}

/// Replaces the name, icon and display name.
pub async fn update_scope(
    realm_id: &str,
    client_id: &str,
    scope_id: &str,
    input: &ScopeInput,
) -> laravel::Result<ScopeOutcome> {
    db::transaction(async |_| {
        if !server_exists(realm_id, client_id).await? {
            return Ok(ScopeOutcome::NoServer);
        }

        let Some(scope) = scope_in_server(client_id, scope_id).await? else {
            return Ok(ScopeOutcome::NoScope);
        };

        if name_taken(client_id, &input.name, Some(&scope.id)).await? {
            return Ok(ScopeOutcome::NameUsed);
        }

        db::table("resource_server_scope")
            .filter(col("id").eq(scope.id.as_str()))
            .update(values! {
                name: input.name.as_str(),
                icon_uri: input.icon_uri.as_deref(),
                display_name: input.display_name.as_deref()
            })
            .await?;

        let saved = scope_in_server(client_id, &scope.id).await?.unwrap_or(scope);

        Ok(ScopeOutcome::Saved(saved))
    })
    .await
}

/// Deletes the scope and its links to resources and permissions; those stay.
pub async fn delete_scope(realm_id: &str, client_id: &str, scope_id: &str) -> laravel::Result<ScopeOutcome> {
    db::transaction(async |_| {
        if !server_exists(realm_id, client_id).await? {
            return Ok(ScopeOutcome::NoServer);
        }

        let Some(scope) = scope_in_server(client_id, scope_id).await? else {
            return Ok(ScopeOutcome::NoScope);
        };

        for table in ["resource_scope", "scope_policy"] {
            db::table(table)
                .filter(col("scope_id").eq(scope.id.as_str()))
                .delete()
                .await?;
        }
        db::table("resource_server_scope")
            .filter(col("id").eq(scope.id.as_str()))
            .delete()
            .await?;

        Ok(ScopeOutcome::Saved(scope))
    })
    .await
}

/// Locks the realm, then checks that the client and its resource server are still there.
async fn server_exists(realm_id: &str, client_id: &str) -> laravel::Result<bool> {
    Ok(lock_realm(realm_id).await?
        && client_in_realm(realm_id, client_id).await?.is_some()
        && has_server(client_id).await?)
}

async fn name_taken(server_id: &str, name: &str, except: Option<&str>) -> laravel::Result<bool> {
    let ids: Vec<String> = db::table("resource_server_scope")
        .filter(col("resource_server_id").eq(server_id))
        .filter(col("name").eq(name))
        .pluck("id")
        .await?;

    Ok(ids.iter().any(|id| Some(id.as_str()) != except))
}
