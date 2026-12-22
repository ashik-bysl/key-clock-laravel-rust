use std::collections::HashMap;

use laravel::db::{self, col};
use serde_json::{Map, Value, json};

use super::tree::Tree;
use crate::models::KeycloakGroup;

pub async fn group_json(group: &KeycloakGroup, tree: &Tree) -> laravel::Result<Value> {
    let mut attributes = attributes_for(std::slice::from_ref(&group.id)).await?;
    let mut out = Map::new();

    out.insert("id".to_string(), json!(group.id));
    out.insert("name".to_string(), json!(group.name));
    out.insert("path".to_string(), json!(tree.path(&group.id)));
    out.insert("subGroupCount".to_string(), json!(tree.children(&group.id).len()));
    out.insert(
        "attributes".to_string(),
        Value::Object(attributes.remove(&group.id).unwrap_or_default()),
    );

    if let Some(parent) = tree.parent_id(&group.id) {
        out.insert("parentId".to_string(), json!(parent));
    }

    out.retain(|_, value| !value.is_null());

    Ok(Value::Object(out))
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
