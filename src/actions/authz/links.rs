use std::collections::HashMap;

use laravel::db::{self, col};
use serde_json::{Map, Value, json};

use crate::models::{ResourceServerPolicy, ResourceServerResource, ResourceServerScope};

const LOGIC: [&str; 2] = ["POSITIVE", "NEGATIVE"];
const DECISION_STRATEGIES: [&str; 3] = ["AFFIRMATIVE", "UNANIMOUS", "CONSENSUS"];

/// Resources that have the scope, ordered by name then id.
pub async fn resources_of_scope(scope_id: &str) -> laravel::Result<Vec<ResourceServerResource>> {
    let links = db::table("resource_scope")
        .filter(col("resource_scope.scope_id").eq(scope_id))
        .filter(col("resource_scope.resource_id").eq(col("resource_server_resource.id")));

    ResourceServerResource::query()
        .filter(db::exists(links))
        .order_by("name")
        .order_by("id")
        .get()
        .await
}

/// Permissions (policies of type `resource` or `scope`) that use the scope, ordered by name then id.
pub async fn permissions_of_scope(scope_id: &str) -> laravel::Result<Vec<ResourceServerPolicy>> {
    let links = db::table("scope_policy")
        .filter(col("scope_policy.scope_id").eq(scope_id))
        .filter(col("scope_policy.policy_id").eq(col("resource_server_policy.id")));

    ResourceServerPolicy::query()
        .filter(db::exists(links))
        .filter(col("type").is_in(&["resource".to_string(), "scope".to_string()]))
        .order_by("name")
        .order_by("id")
        .get()
        .await
}

/// Permissions (policies of type `resource` or `scope`) that apply to the resource, ordered by name then id.
pub async fn permissions_of_resource(resource_id: &str) -> laravel::Result<Vec<ResourceServerPolicy>> {
    let links = db::table("resource_policy")
        .filter(col("resource_policy.resource_id").eq(resource_id))
        .filter(col("resource_policy.policy_id").eq(col("resource_server_policy.id")));

    ResourceServerPolicy::query()
        .filter(db::exists(links))
        .filter(col("type").is_in(&["resource".to_string(), "scope".to_string()]))
        .order_by("name")
        .order_by("id")
        .get()
        .await
}

/// Scopes attached to the resource, ordered by name then id.
pub async fn scopes_of_resource(resource_id: &str) -> laravel::Result<Vec<ResourceServerScope>> {
    let links = db::table("resource_scope")
        .filter(col("resource_scope.resource_id").eq(resource_id))
        .filter(col("resource_scope.scope_id").eq(col("resource_server_scope.id")));

    ResourceServerScope::query()
        .filter(db::exists(links))
        .order_by("name")
        .order_by("id")
        .get()
        .await
}

/// `{_id, name, type, icon_uri, displayName, ownerManagedAccess, owner: {id}, uris}` without the empty fields.
pub async fn resources_json(resources: &[ResourceServerResource]) -> laravel::Result<Vec<Value>> {
    #[derive(db::FromRow)]
    struct Uri {
        resource_id: String,
        value: String,
    }

    let ids: Vec<String> = resources.iter().map(|resource| resource.id.clone()).collect();
    let mut uris: HashMap<String, Vec<String>> = HashMap::new();

    for chunk in ids.chunks(1000) {
        let rows: Vec<Uri> = db::table("resource_uris")
            .filter(col("resource_id").is_in(chunk))
            .order_by("value")
            .get()
            .await?;

        for row in rows {
            uris.entry(row.resource_id).or_default().push(row.value);
        }
    }

    Ok(resources
        .iter()
        .map(|resource| {
            let mut out = Map::new();

            out.insert("_id".to_string(), json!(resource.id));
            out.insert("name".to_string(), json!(resource.name));

            for (key, value) in [
                ("type", &resource.r#type),
                ("icon_uri", &resource.icon_uri),
                ("displayName", &resource.display_name),
            ] {
                if let Some(text) = value.as_ref().filter(|text| !text.is_empty()) {
                    out.insert(key.to_string(), json!(text));
                }
            }

            out.insert("ownerManagedAccess".to_string(), json!(resource.owner_managed_access));
            out.insert("owner".to_string(), json!({"id": resource.owner}));

            if let Some(list) = uris.remove(&resource.id) {
                out.insert("uris".to_string(), json!(list));
            }

            Value::Object(out)
        })
        .collect())
}

/// `{id, name, description, type, logic, decisionStrategy}` without the empty fields.
pub fn permissions_json(policies: &[ResourceServerPolicy]) -> Vec<Value> {
    policies
        .iter()
        .map(|policy| {
            let mut out = Map::new();

            out.insert("id".to_string(), json!(policy.id));
            out.insert("name".to_string(), json!(policy.name));

            if let Some(text) = policy.description.as_ref().filter(|text| !text.is_empty()) {
                out.insert("description".to_string(), json!(text));
            }

            out.insert("type".to_string(), json!(policy.r#type));
            out.insert("logic".to_string(), json!(label(&LOGIC, policy.logic, 0)));
            out.insert(
                "decisionStrategy".to_string(),
                json!(label(&DECISION_STRATEGIES, policy.decision_strategy, 1)),
            );

            Value::Object(out)
        })
        .collect()
}

fn label(names: &[&'static str], stored: Option<i16>, default: usize) -> &'static str {
    stored
        .and_then(|value| usize::try_from(value).ok())
        .and_then(|index| names.get(index))
        .unwrap_or(&names[default])
}
