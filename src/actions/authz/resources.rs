use std::collections::HashMap;

use laravel::db::{self, col};
use serde_json::{Map, Value, json};

use super::links::resources_json;
use super::scopes::{scope_in_server, scope_json, scope_named};
use crate::actions::groups::search::page;
use crate::models::{ResourceAttribute, ResourceServerResource, ResourceServerScope};

#[derive(Default)]
pub struct Filters<'a> {
    pub name: Option<&'a str>,
    pub exact_name: bool,
    pub uri: Option<&'a str>,
    pub owner: Option<&'a str>,
    pub kind: Option<&'a str>,
    pub scope: Option<&'a str>,
    pub id: Option<&'a str>,
}

pub async fn resource_in_server(server_id: &str, resource_id: &str) -> laravel::Result<Option<ResourceServerResource>> {
    if resource_id.contains('\0') {
        return Ok(None);
    }

    ResourceServerResource::query()
        .filter(ResourceServerResource::resource_server_id.eq(server_id))
        .filter(ResourceServerResource::id.eq(resource_id))
        .first()
        .await
}

fn given(text: Option<&str>) -> Option<&str> {
    text.filter(|text| !text.is_empty())
}

/// The resources of the server ordered by name then id; `Err` carries a 400 message.
pub async fn find(
    server_id: &str,
    filters: &Filters<'_>,
    first: Option<i64>,
    max: Option<i64>,
) -> laravel::Result<Result<Vec<ResourceServerResource>, String>> {
    let texts = [
        filters.name,
        filters.uri,
        filters.owner,
        filters.kind,
        filters.scope,
        filters.id,
    ];

    if texts.iter().flatten().any(|text| text.contains('\0')) {
        return Ok(Err("Filter values cannot contain NUL.".to_string()));
    }

    let mut query = ResourceServerResource::query().filter(ResourceServerResource::resource_server_id.eq(server_id));

    if let Some(name) = given(filters.name) {
        query = if filters.exact_name {
            query.filter(ResourceServerResource::name.eq(name))
        } else {
            query.filter(col("name").contains(name))
        };
    }

    if let Some(owner) = given(filters.owner) {
        query = query.filter(ResourceServerResource::owner.eq(owner));
    }

    if let Some(kind) = given(filters.kind) {
        query = query.filter(col("type").eq(kind));
    }

    if let Some(id) = given(filters.id) {
        query = query.filter(ResourceServerResource::id.eq(id));
    }

    if let Some(uri) = given(filters.uri) {
        let uris = db::table("resource_uris")
            .filter(col("resource_uris.resource_id").eq(col("resource_server_resource.id")))
            .filter(col("resource_uris.value").eq(uri));

        query = query.filter(db::exists(uris));
    }

    if let Some(scope) = given(filters.scope) {
        let mut ids = Vec::new();

        if let Some(found) = scope_in_server(server_id, scope).await? {
            ids.push(found.id);
        }

        if let Some(found) = scope_named(server_id, scope).await? {
            ids.push(found.id);
        }

        let links = db::table("resource_scope")
            .filter(col("resource_scope.resource_id").eq(col("resource_server_resource.id")))
            .filter(col("resource_scope.scope_id").is_in(&ids));

        query = query.filter(db::exists(links));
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

/// The resource whose name is exactly `name`; the first by id when two owners share it.
pub async fn named(server_id: &str, name: &str) -> laravel::Result<Option<ResourceServerResource>> {
    ResourceServerResource::query()
        .filter(ResourceServerResource::resource_server_id.eq(server_id))
        .filter(ResourceServerResource::name.eq(name))
        .order_by("id")
        .first()
        .await
}

/// The brief form plus `scopes` and `attributes`, each left out when empty; three queries for the whole page.
pub async fn detail_json(resources: &[ResourceServerResource]) -> laravel::Result<Vec<Value>> {
    #[derive(db::FromRow)]
    struct Link {
        resource_id: String,
        scope_id: String,
    }

    let ids: Vec<String> = resources.iter().map(|resource| resource.id.clone()).collect();
    let mut linked: HashMap<String, Vec<String>> = HashMap::new();
    let mut scope_ids = Vec::new();

    for chunk in ids.chunks(1000) {
        let links: Vec<Link> = db::table("resource_scope")
            .filter(col("resource_id").is_in(chunk))
            .get()
            .await?;

        for link in links {
            scope_ids.push(link.scope_id.clone());
            linked.entry(link.scope_id).or_default().push(link.resource_id);
        }
    }

    let mut scopes: HashMap<String, Vec<Value>> = HashMap::new();

    for chunk in scope_ids.chunks(1000) {
        let found = ResourceServerScope::query()
            .filter(col("id").is_in(chunk))
            .order_by("name")
            .order_by("id")
            .get()
            .await?;

        for scope in found {
            for resource_id in linked.get(&scope.id).into_iter().flatten() {
                scopes.entry(resource_id.clone()).or_default().push(scope_json(&scope));
            }
        }
    }

    let mut attributes = attributes_of(&ids).await?;
    let mut out = resources_json(resources).await?;

    for (resource, json) in resources.iter().zip(out.iter_mut()) {
        if let Some(list) = scopes.remove(&resource.id) {
            json["scopes"] = json!(list);
        }

        if let Some(map) = attributes.remove(&resource.id).filter(|map| !map.is_empty()) {
            json["attributes"] = Value::Object(map);
        }
    }

    Ok(out)
}

/// Attribute name to its values, per resource, values in stored order.
pub async fn attributes_of(resource_ids: &[String]) -> laravel::Result<HashMap<String, Map<String, Value>>> {
    let mut out: HashMap<String, Map<String, Value>> = HashMap::new();

    for chunk in resource_ids.chunks(1000) {
        let rows = ResourceAttribute::query()
            .filter(col("resource_id").is_in(chunk))
            .order_by("id")
            .get()
            .await?;

        for row in rows {
            let map = out.entry(row.resource_id).or_default();
            let values = map.entry(row.name).or_insert_with(|| json!([]));

            if let (Some(list), Some(value)) = (values.as_array_mut(), row.value) {
                list.push(json!(value));
            }
        }
    }

    Ok(out)
}
