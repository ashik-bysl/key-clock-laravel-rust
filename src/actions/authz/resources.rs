use std::collections::HashMap;

use laravel::db::{self, col, values};
use serde_json::{Map, Value, json};

use super::links::resources_json;
use super::scopes::{scope_in_server, scope_json, scope_named, server_exists};
use crate::actions::groups::search::page;
use crate::actions::realms::lifecycle::purge;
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

/// The brief form plus `scopes` and `attributes`, each left out when empty; a few queries for the whole page.
pub async fn detail_json(resources: &[ResourceServerResource]) -> laravel::Result<Vec<Value>> {
    #[derive(db::FromRow)]
    struct Link {
        resource_id: String,
        scope_id: String,
    }

    let ids: Vec<String> = resources.iter().map(|resource| resource.id.clone()).collect();
    let mut scopes: HashMap<String, Vec<Value>> = HashMap::new();

    for chunk in ids.chunks(1000) {
        let links: Vec<Link> = db::table("resource_scope")
            .filter(col("resource_id").is_in(chunk))
            .get()
            .await?;
        let mut linked: HashMap<String, Vec<String>> = HashMap::new();

        for link in links {
            linked.entry(link.scope_id).or_default().push(link.resource_id);
        }

        let in_chunk = db::table("resource_scope")
            .filter(col("resource_scope.resource_id").is_in(chunk))
            .filter(col("resource_scope.scope_id").eq(col("resource_server_scope.id")));
        let found = ResourceServerScope::query()
            .filter(db::exists(in_chunk))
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

/// Attribute name to its values, per resource, ordered by name then value.
pub async fn attributes_of(resource_ids: &[String]) -> laravel::Result<HashMap<String, Map<String, Value>>> {
    let mut out: HashMap<String, Map<String, Value>> = HashMap::new();

    for chunk in resource_ids.chunks(1000) {
        let rows = ResourceAttribute::query()
            .filter(col("resource_id").is_in(chunk))
            .order_by("name")
            .order_by("value")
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

const LONGEST: usize = 255;
const MOST: usize = 1000;
const MOST_VALUES: usize = 1000;
const PERMISSION_TYPES: [&str; 2] = ["resource", "scope"];

pub enum ResourceOutcome {
    Saved(ResourceServerResource),
    NameUsed,
    NoServer,
    NoResource,
    NoScope,
}

enum ScopeRef {
    Id(String),
    Name(String),
}

pub struct ResourceInput {
    name: String,
    kind: Option<String>,
    icon_uri: Option<String>,
    display_name: Option<String>,
    managed: bool,
    owner: Option<String>,
    uris: Vec<String>,
    scopes: Vec<ScopeRef>,
    attributes: Vec<(String, Vec<String>)>,
}

fn text_of(value: &Value, what: &str) -> Result<String, String> {
    match value {
        Value::String(text) if text.chars().count() <= LONGEST && !text.contains('\0') => Ok(text.clone()),
        _ => Err(format!("{what} must be text of at most 255 characters.")),
    }
}

fn optional(body: &Map<String, Value>, key: &str) -> Result<Option<String>, String> {
    match body.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => Ok(Some(text_of(value, key)?).filter(|text| !text.is_empty())),
    }
}

fn list<'a>(body: &'a Map<String, Value>, key: &str) -> Result<&'a [Value], String> {
    match body.get(key) {
        None | Some(Value::Null) => Ok(&[]),
        Some(Value::Array(items)) if items.len() <= MOST => Ok(items),
        Some(_) => Err(format!("{key} must be a list of at most 1000 items.")),
    }
}

fn named_text(value: &Value, what: &str) -> Result<String, String> {
    let text = text_of(value, what)?;

    if text.is_empty() {
        return Err(format!("{what} cannot be empty."));
    }

    Ok(text)
}

pub fn validate_resource(body: &Value) -> Result<ResourceInput, String> {
    let body = body.as_object().ok_or("The body must be a JSON object.")?;

    let name = optional(body, "name")?.ok_or("The name is required.")?;

    let managed = match body.get("ownerManagedAccess") {
        None | Some(Value::Null) => false,
        Some(Value::Bool(flag)) => *flag,
        Some(_) => return Err("ownerManagedAccess must be a boolean.".to_string()),
    };

    let owner = match body.get("owner") {
        None | Some(Value::Null) => None,
        Some(Value::Object(object)) => match object.get("id") {
            None | Some(Value::Null) => None,
            Some(id) => Some(named_text(id, "owner")?),
        },
        Some(value) => Some(named_text(value, "owner")?),
    };

    let mut uris = Vec::new();
    let items = match (body.get("uris"), body.get("uri")) {
        (None | Some(Value::Null), Some(Value::String(uri))) => vec![Value::String(uri.clone())],
        _ => list(body, "uris")?.to_vec(),
    };

    for item in &items {
        let uri = named_text(item, "uris")?;

        if !uris.contains(&uri) {
            uris.push(uri);
        }
    }

    let mut scopes = Vec::new();

    for item in list(body, "scopes")? {
        let object = item.as_object().ok_or("scopes must hold objects.")?;

        let scope = match (object.get("id"), object.get("name")) {
            (Some(id), _) if !id.is_null() => ScopeRef::Id(text_of(id, "scope id")?),
            (_, Some(name)) if !name.is_null() => ScopeRef::Name(named_text(name, "scope name")?),
            _ => return Err("Each scope needs an id or a name.".to_string()),
        };

        scopes.push(scope);
    }

    let mut attributes = Vec::new();
    let mut total = 0;

    match body.get("attributes") {
        None | Some(Value::Null) => {}
        Some(Value::Object(map)) if map.len() <= MOST => {
            for (key, values) in map {
                let key = named_text(&Value::String(key.clone()), "attribute name")?;
                let values = values
                    .as_array()
                    .filter(|values| values.len() <= MOST)
                    .ok_or("attribute values must be lists of at most 1000 texts.")?;
                let values = values
                    .iter()
                    .map(|value| text_of(value, "attribute value"))
                    .collect::<Result<Vec<_>, _>>()?;

                total += values.len();

                if total > MOST_VALUES {
                    return Err("attributes can hold at most 1000 values in all.".to_string());
                }

                attributes.push((key, values));
            }
        }
        Some(_) => return Err("attributes must be an object of at most 1000 keys.".to_string()),
    }

    Ok(ResourceInput {
        name,
        kind: optional(body, "type")?,
        icon_uri: optional(body, "icon_uri")?,
        display_name: optional(body, "displayName")?,
        managed,
        owner,
        uris,
        scopes,
        attributes,
    })
}

pub async fn create_resource(
    realm_id: &str,
    client_id: &str,
    input: &ResourceInput,
) -> laravel::Result<ResourceOutcome> {
    db::transaction(async |_| {
        if !server_exists(realm_id, client_id).await? {
            return Ok(ResourceOutcome::NoServer);
        }

        let owner = input.owner.as_deref().unwrap_or(client_id);

        if name_taken(client_id, &input.name, owner, None).await? {
            return Ok(ResourceOutcome::NameUsed);
        }

        let Some(known) = known_scopes(client_id, &input.scopes).await? else {
            return Ok(ResourceOutcome::NoScope);
        };

        let id = uuid::Uuid::new_v4().to_string();

        db::table("resource_server_resource")
            .insert(values! {
                id: id.as_str(), name: input.name.as_str(), type: input.kind.as_deref(),
                icon_uri: input.icon_uri.as_deref(), owner: owner, resource_server_id: client_id,
                owner_managed_access: input.managed, display_name: input.display_name.as_deref()
            })
            .await?;
        fill(client_id, &id, input, known).await?;

        Ok(match resource_in_server(client_id, &id).await? {
            Some(resource) => ResourceOutcome::Saved(resource),
            None => ResourceOutcome::NoResource,
        })
    })
    .await
}

/// Replaces everything but the id and the owner.
pub async fn update_resource(
    realm_id: &str,
    client_id: &str,
    resource_id: &str,
    input: &ResourceInput,
) -> laravel::Result<ResourceOutcome> {
    db::transaction(async |_| {
        if !server_exists(realm_id, client_id).await? {
            return Ok(ResourceOutcome::NoServer);
        }

        let Some(resource) = resource_in_server(client_id, resource_id).await? else {
            return Ok(ResourceOutcome::NoResource);
        };

        if name_taken(client_id, &input.name, &resource.owner, Some(&resource.id)).await? {
            return Ok(ResourceOutcome::NameUsed);
        }

        let Some(known) = known_scopes(client_id, &input.scopes).await? else {
            return Ok(ResourceOutcome::NoScope);
        };

        db::table("resource_server_resource")
            .filter(col("id").eq(resource.id.as_str()))
            .update(values! {
                name: input.name.as_str(), type: input.kind.as_deref(), icon_uri: input.icon_uri.as_deref(),
                owner_managed_access: input.managed, display_name: input.display_name.as_deref()
            })
            .await?;

        for table in ["resource_uris", "resource_attribute", "resource_scope"] {
            db::table(table)
                .filter(col("resource_id").eq(resource.id.as_str()))
                .delete()
                .await?;
        }

        fill(client_id, &resource.id, input, known).await?;

        Ok(match resource_in_server(client_id, &resource.id).await? {
            Some(saved) => ResourceOutcome::Saved(saved),
            None => ResourceOutcome::NoResource,
        })
    })
    .await
}

/// Deletes the resource, the permissions that apply to it alone, and what hangs off both.
pub async fn delete_resource(realm_id: &str, client_id: &str, resource_id: &str) -> laravel::Result<ResourceOutcome> {
    db::transaction(async |_| {
        if !server_exists(realm_id, client_id).await? {
            return Ok(ResourceOutcome::NoServer);
        }

        let Some(resource) = resource_in_server(client_id, resource_id).await? else {
            return Ok(ResourceOutcome::NoResource);
        };

        let linked: Vec<String> = db::table("resource_policy")
            .filter(col("resource_id").eq(resource.id.as_str()))
            .pluck("policy_id")
            .await?;

        for policy_id in linked {
            let alone = db::table("resource_policy")
                .filter(col("policy_id").eq(policy_id.as_str()))
                .filter(col("resource_id").ne(resource.id.as_str()))
                .count()
                .await?
                == 0;
            let permission = db::table("resource_server_policy")
                .filter(col("id").eq(policy_id.as_str()))
                .filter(col("type").is_in(PERMISSION_TYPES.map(String::from)))
                .exists()
                .await?;

            if alone && permission {
                purge("resource_server_policy", "id", &policy_id).await?;
            }
        }

        purge("resource_server_resource", "id", &resource.id).await?;

        Ok(ResourceOutcome::Saved(resource))
    })
    .await
}

async fn name_taken(server_id: &str, name: &str, owner: &str, except: Option<&str>) -> laravel::Result<bool> {
    let ids: Vec<String> = db::table("resource_server_resource")
        .filter(col("resource_server_id").eq(server_id))
        .filter(col("name").eq(name))
        .filter(col("owner").eq(owner))
        .pluck("id")
        .await?;

    Ok(ids.iter().any(|id| Some(id.as_str()) != except))
}

/// The ids of the scopes the body names that already exist, or `None` when a given id is not a scope of the server.
async fn known_scopes(server_id: &str, wanted: &[ScopeRef]) -> laravel::Result<Option<Vec<String>>> {
    let mut ids = Vec::new();

    for scope in wanted {
        let found = match scope {
            ScopeRef::Id(id) => match scope_in_server(server_id, id).await? {
                Some(found) => Some(found),
                None => return Ok(None),
            },
            ScopeRef::Name(name) => scope_named(server_id, name).await?,
        };

        if let Some(found) = found.filter(|found| !ids.contains(&found.id)) {
            ids.push(found.id);
        }
    }

    Ok(Some(ids))
}

/// Writes the URIs, the attributes and the scope links, creating the scopes that only had a name.
async fn fill(
    server_id: &str,
    resource_id: &str,
    input: &ResourceInput,
    mut scope_ids: Vec<String>,
) -> laravel::Result<()> {
    for uri in &input.uris {
        db::table("resource_uris")
            .insert(values! { resource_id: resource_id, value: uri.as_str() })
            .await?;
    }

    for (name, items) in &input.attributes {
        for value in items {
            db::table("resource_attribute")
                .insert(values! {
                    id: uuid::Uuid::new_v4().to_string(), name: name.as_str(), value: value.as_str(),
                    resource_id: resource_id
                })
                .await?;
        }
    }

    for scope in &input.scopes {
        let ScopeRef::Name(name) = scope else { continue };

        if scope_named(server_id, name).await?.is_none() {
            let id = uuid::Uuid::new_v4().to_string();

            db::table("resource_server_scope")
                .insert(values! { id: id.as_str(), name: name.as_str(), resource_server_id: server_id })
                .await?;
            scope_ids.push(id);
        }
    }

    for scope_id in scope_ids {
        db::table("resource_scope")
            .insert(values! { resource_id: resource_id, scope_id: scope_id.as_str() })
            .await?;
    }

    Ok(())
}
