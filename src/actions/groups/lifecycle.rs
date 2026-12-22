use laravel::db::{self, col, values};
use laravel::model::create;
use serde_json::{Map, Value};

use super::lookup::group_in_realm;
use super::representation::{name_of, present, scalar_text};
use super::tree::{TOP_LEVEL, Tree};
use crate::actions::realms::lifecycle::purge;
use crate::models::{KeycloakGroup, Realm};

pub enum GroupOutcome {
    Created(String),
    Saved,
    NameUsed,
    NotFound,
    Cycle,
}

/// Creates a group under `parent` (top level when `None`), or moves the group the body names by `id` there.
pub async fn create_group(
    realm: &Realm,
    parent: Option<&KeycloakGroup>,
    body: &Map<String, Value>,
) -> laravel::Result<GroupOutcome> {
    let parent_id = parent.map_or(TOP_LEVEL, |parent| parent.id.as_str());

    if let Some(id) = present(body, "id").and_then(Value::as_str) {
        return move_group(realm, parent_id, id).await;
    }

    let name = name_of(body).expect("validated and required");

    if sibling_named(&realm.id, parent_id, &name, None).await? {
        return Ok(GroupOutcome::NameUsed);
    }

    let saved = db::transaction(async |_| {
        let id = uuid::Uuid::new_v4().to_string();

        create!(KeycloakGroup {
            id: id.clone(),
            name: name.clone(),
            parent_group: parent_id,
            realm_id: realm.id.clone()
        })
        .await?;

        if let Some(Value::Object(attributes)) = present(body, "attributes") {
            replace_attributes(&id, attributes).await?;
        }

        Ok(id)
    })
    .await;

    match saved {
        Ok(id) => Ok(GroupOutcome::Created(id)),
        Err(error) if db::is_unique_violation(&error) && sibling_named(&realm.id, parent_id, &name, None).await? => {
            Ok(GroupOutcome::NameUsed)
        }
        Err(error) => Err(error),
    }
}

async fn move_group(realm: &Realm, parent_id: &str, id: &str) -> laravel::Result<GroupOutcome> {
    let Some(group) = group_in_realm(&realm.id, id).await? else {
        return Ok(GroupOutcome::NotFound);
    };

    if group.parent_group == parent_id {
        return Ok(GroupOutcome::Saved);
    }

    let tree = Tree::load(&realm.id).await?;

    if parent_id != TOP_LEVEL && tree.is_within(&group.id, parent_id) {
        return Ok(GroupOutcome::Cycle);
    }

    let name = group.name.clone().unwrap_or_default();

    if sibling_named(&realm.id, parent_id, &name, Some(&group.id)).await? {
        return Ok(GroupOutcome::NameUsed);
    }

    let moved = db::table("keycloak_group")
        .filter(col("id").eq(group.id.as_str()))
        .update(values! { parent_group: parent_id })
        .await;

    match moved {
        Ok(_) => Ok(GroupOutcome::Saved),
        Err(error) if db::is_unique_violation(&error) => Ok(GroupOutcome::NameUsed),
        Err(error) => Err(error),
    }
}

pub async fn sibling_named(realm_id: &str, parent_id: &str, name: &str, own_id: Option<&str>) -> laravel::Result<bool> {
    let mut query = db::table("keycloak_group")
        .filter(col("realm_id").eq(realm_id))
        .filter(col("parent_group").eq(parent_id))
        .filter(col("name").eq(name));

    if let Some(id) = own_id {
        query = query.filter(col("id").ne(id));
    }

    query.exists().await
}

/// Replaces the whole attribute map of a group.
pub async fn replace_attributes(group_id: &str, attributes: &Map<String, Value>) -> laravel::Result<()> {
    db::table("group_attribute")
        .filter(col("group_id").eq(group_id))
        .delete()
        .await?;

    for (name, value) in attributes {
        let items: Vec<&Value> = match value {
            Value::Array(items) => items.iter().collect(),
            single => vec![single],
        };

        for text in items.into_iter().filter_map(scalar_text) {
            db::table("group_attribute")
                .insert(values! { id: uuid::Uuid::new_v4().to_string(), group_id: group_id, name: name.as_str(), value: text })
                .await?;
        }
    }

    Ok(())
}

/// Renames the group and replaces its attributes, for the keys the body carries. The parent never changes.
pub async fn update_group(group: &KeycloakGroup, body: &Map<String, Value>) -> laravel::Result<GroupOutcome> {
    let new_name = name_of(body).filter(|name| Some(name.as_str()) != group.name.as_deref());
    let realm_id = group.realm_id.as_deref().unwrap_or_default();

    if let Some(name) = &new_name
        && sibling_named(realm_id, &group.parent_group, name, Some(&group.id)).await?
    {
        return Ok(GroupOutcome::NameUsed);
    }

    let saved = db::transaction(async |_| {
        if let Some(name) = &new_name {
            db::table("keycloak_group")
                .filter(col("id").eq(group.id.as_str()))
                .update(values! { name: name.as_str() })
                .await?;
        }

        if let Some(Value::Object(attributes)) = present(body, "attributes") {
            replace_attributes(&group.id, attributes).await?;
        }

        Ok(())
    })
    .await;

    match saved {
        Ok(()) => Ok(GroupOutcome::Saved),
        Err(error) if db::is_unique_violation(&error) => Ok(GroupOutcome::NameUsed),
        Err(error) => Err(error),
    }
}

/// Deletes the group, every group below it, and the rows that belong to them. `purge` stops at
/// self-references, so each group goes on its own, deepest first.
pub async fn delete_group(realm_id: &str, group_id: &str) -> laravel::Result<()> {
    let tree = Tree::load(realm_id).await?;
    let mut doomed = tree.descendants(group_id);
    doomed.reverse();
    doomed.push(group_id.to_string());

    db::transaction(async |_| {
        for id in &doomed {
            purge("keycloak_group", "id", id).await?;
        }

        Ok(())
    })
    .await
}
