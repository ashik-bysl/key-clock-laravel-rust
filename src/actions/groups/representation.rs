use std::collections::HashMap;

use laravel::db::{self, col};
use serde_json::{Map, Value, json};

use super::tree::{MAX_DEPTH, Tree};
use crate::models::KeycloakGroup;

/// How much of a group to show.
#[derive(Clone, Copy)]
pub struct View {
    pub brief: bool,
    pub count: bool,
    pub nest: bool,
}

impl View {
    pub const FULL: View = View {
        brief: false,
        count: true,
        nest: false,
    };
}

pub async fn group_json(group: &KeycloakGroup, tree: &Tree) -> laravel::Result<Value> {
    groups_json(&[group], tree, View::FULL)
        .await
        .map(|mut groups| groups.remove(0))
}

/// Renders groups with one attribute query for all of them and everything they nest.
pub async fn groups_json(groups: &[&KeycloakGroup], tree: &Tree, view: View) -> laravel::Result<Vec<Value>> {
    let attributes = if view.brief {
        HashMap::new()
    } else {
        let mut ids: Vec<String> = groups.iter().map(|group| group.id.clone()).collect();

        if view.nest {
            for group in groups {
                ids.extend(tree.descendants(&group.id));
            }
        }

        attributes_for(&ids).await?
    };

    Ok(groups
        .iter()
        .map(|group| render(group, tree, &attributes, view, 1))
        .collect())
}

fn render(
    group: &KeycloakGroup,
    tree: &Tree,
    attributes: &HashMap<String, Map<String, Value>>,
    view: View,
    level: usize,
) -> Value {
    let mut out = Map::new();

    out.insert("id".to_string(), json!(group.id));
    out.insert("name".to_string(), json!(group.name));
    out.insert("path".to_string(), json!(tree.path(&group.id)));

    if view.count {
        out.insert("subGroupCount".to_string(), json!(tree.children(&group.id).len()));
    }

    if !view.brief {
        out.insert(
            "attributes".to_string(),
            Value::Object(attributes.get(&group.id).cloned().unwrap_or_default()),
        );

        if let Some(parent) = tree.parent_id(&group.id) {
            out.insert("parentId".to_string(), json!(parent));
        }
    }

    if view.nest && level < MAX_DEPTH {
        let children = tree.children(&group.id);

        if !children.is_empty() {
            let nested: Vec<Value> = children
                .iter()
                .map(|child| render(child, tree, attributes, view, level + 1))
                .collect();

            out.insert("subGroups".to_string(), Value::Array(nested));
        }
    }

    out.retain(|_, value| !value.is_null());

    Value::Object(out)
}

/// Attributes of several groups in one query: group id → name → array of strings.
pub async fn attributes_for(ids: &[String]) -> laravel::Result<HashMap<String, Map<String, Value>>> {
    #[derive(db::FromRow)]
    struct Row {
        group_id: String,
        name: String,
        value: Option<String>,
    }

    let mut found: HashMap<String, Map<String, Value>> = HashMap::new();

    for chunk in ids.chunks(1000) {
        let rows: Vec<Row> = db::table("group_attribute")
            .filter(col("group_id").is_in(chunk))
            .order_by("name")
            .get()
            .await?;

        for row in rows {
            let Some(value) = row.value else { continue };

            found
                .entry(row.group_id)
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
        let valid = value
            .as_str()
            .map(str::trim)
            .is_some_and(|name| !name.is_empty() && name.chars().count() <= 255 && !name.chars().any(char::is_control));

        if !valid {
            return Err("Invalid name.".to_string());
        }
    }

    if present(body, "id").is_some_and(|id| !id.is_string()) {
        return Err("Invalid id.".to_string());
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
