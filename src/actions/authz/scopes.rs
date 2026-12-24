use laravel::db::col;
use serde_json::{Map, Value, json};

use crate::actions::groups::search::page;
use crate::models::ResourceServerScope;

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

pub fn scope_text_in_range(text: &str) -> bool {
    text.chars().count() <= 255 && !text.contains('\0')
}
