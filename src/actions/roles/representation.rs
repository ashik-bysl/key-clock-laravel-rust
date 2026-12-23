use std::collections::{HashMap, HashSet};

use laravel::db::{self, col};
use serde_json::{Map, Value, json};

use crate::models::KeycloakRole;

pub async fn role_json(role: &KeycloakRole, full: bool) -> laravel::Result<Value> {
    roles_json(std::slice::from_ref(role), full)
        .await
        .map(|mut roles| roles.remove(0))
}

/// Renders roles with one query for their attributes and one for their composite flags.
pub async fn roles_json(roles: &[KeycloakRole], full: bool) -> laravel::Result<Vec<Value>> {
    let ids: Vec<String> = roles.iter().map(|role| role.id.clone()).collect();
    let composites = composite_ids(&ids).await?;
    let attributes = if full {
        attributes_for(&ids).await?
    } else {
        HashMap::new()
    };

    Ok(roles
        .iter()
        .map(|role| {
            let mut out = Map::new();

            out.insert("id".to_string(), json!(role.id));
            out.insert("name".to_string(), json!(role.name));
            out.insert("description".to_string(), json!(role.description));
            out.insert("composite".to_string(), json!(composites.contains(&role.id)));
            out.insert("clientRole".to_string(), json!(role.client_role));
            out.insert("containerId".to_string(), json!(container_id(role)));

            if full {
                out.insert(
                    "attributes".to_string(),
                    Value::Object(attributes.get(&role.id).cloned().unwrap_or_default()),
                );
            }

            out.retain(|_, value| !value.is_null());

            Value::Object(out)
        })
        .collect())
}

fn container_id(role: &KeycloakRole) -> Option<&String> {
    if role.client_role {
        role.client.as_ref()
    } else {
        role.realm_id.as_ref()
    }
}

/// The ids among `ids` that have at least one child role.
async fn composite_ids(ids: &[String]) -> laravel::Result<HashSet<String>> {
    let mut found = HashSet::new();

    for chunk in ids.chunks(1000) {
        let parents: Vec<String> = db::table("composite_role")
            .filter(col("composite").is_in(chunk))
            .pluck("composite")
            .await?;

        found.extend(parents);
    }

    Ok(found)
}

/// Attributes of several roles in one query: role id → name → array of strings.
pub async fn attributes_for(ids: &[String]) -> laravel::Result<HashMap<String, Map<String, Value>>> {
    #[derive(db::FromRow)]
    struct Row {
        role_id: String,
        name: String,
        value: Option<String>,
    }

    let mut found: HashMap<String, Map<String, Value>> = HashMap::new();

    for chunk in ids.chunks(1000) {
        let rows: Vec<Row> = db::table("role_attribute")
            .filter(col("role_id").is_in(chunk))
            .order_by("name")
            .get()
            .await?;

        for row in rows {
            let Some(value) = row.value else { continue };

            found
                .entry(row.role_id)
                .or_default()
                .entry(row.name)
                .or_insert_with(|| Value::Array(Vec::new()))
                .as_array_mut()
                .expect("created as an array")
                .push(Value::String(value));
        }
    }

    Ok(found)
}

pub fn validate(body: &Value) -> Result<(), String> {
    let Some(body) = body.as_object() else {
        return Err("The body must be a JSON object.".to_string());
    };

    if let Some(value) = present(body, "name") {
        let valid = value.as_str().map(str::trim).is_some_and(|name| {
            !name.is_empty()
                && name.chars().count() <= 255
                && !name.chars().any(char::is_control)
                && !matches!(name, "." | "..")
        });

        if !valid {
            return Err("Invalid name.".to_string());
        }
    }

    if let Some(value) = present(body, "description") {
        let valid = value
            .as_str()
            .is_some_and(|text| text.chars().count() <= 255 && !text.contains('\0'));

        if !valid {
            return Err("Invalid description.".to_string());
        }
    }

    if let Some(value) = present(body, "attributes") {
        let valid = value.as_object().is_some_and(|entries| {
            entries.iter().all(|(name, value)| {
                let items: Vec<&Value> = match value {
                    Value::Array(items) => items.iter().collect(),
                    single => vec![single],
                };

                !name.is_empty()
                    && name.chars().count() <= 255
                    && !name.contains('\0')
                    && items.iter().all(|item| {
                        scalar_text(item).is_some_and(|text| text.chars().count() <= 255 && !text.contains('\0'))
                    })
            })
        });

        if !valid {
            return Err("Invalid value for attributes.".to_string());
        }
    }

    Ok(())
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
