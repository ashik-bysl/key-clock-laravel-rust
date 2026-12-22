use std::collections::HashMap;

use laravel::db::{self, col};
use serde_json::{Map, Value, json};

use super::tree::Tree;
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
        .map(|group| render(group, tree, &attributes, view))
        .collect())
}

fn render(group: &KeycloakGroup, tree: &Tree, attributes: &HashMap<String, Map<String, Value>>, view: View) -> Value {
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

    if view.nest {
        let children = tree.children(&group.id);

        if !children.is_empty() {
            let nested: Vec<Value> = children
                .iter()
                .map(|child| render(child, tree, attributes, view))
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
