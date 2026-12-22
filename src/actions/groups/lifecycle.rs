use laravel::db::{self, col, values};
use laravel::model::create;
use serde_json::{Map, Value};

use super::lookup::group_in_realm;
use super::representation::{name_of, present, scalar_text};
use super::tree::{MAX_DEPTH, TOP_LEVEL, Tree};
use crate::actions::realms::lifecycle::purge;
use crate::models::{KeycloakGroup, Realm};

pub enum GroupOutcome {
    Created(String),
    Saved,
    NameUsed,
    NotFound,
    Cycle,
    TooDeep,
}

/// Holds the realm's row lock until the surrounding transaction ends, so group writes of one realm run one at a time.
/// Without it, two moves can each pass the cycle check and together make a cycle, and a child can land under a parent
/// that a concurrent delete is removing.
async fn lock_realm(realm_id: &str) -> laravel::Result<()> {
    let _: Option<String> = db::table("realm")
        .filter(col("id").eq(realm_id))
        .lock_for_update()
        .value("id")
        .await?;

    Ok(())
}

/// Creates a group under `parent` (top level when `None`), or moves the group the body names by `id` there.
pub async fn create_group(
    realm: &Realm,
    parent: Option<&KeycloakGroup>,
    body: &Map<String, Value>,
) -> laravel::Result<GroupOutcome> {
    let saved = db::transaction(async |_| {
        lock_realm(&realm.id).await?;

        let parent_id = match parent {
            Some(parent) => match group_in_realm(&realm.id, &parent.id).await? {
                Some(parent) => parent.id,
                None => return Ok(GroupOutcome::NotFound),
            },
            None => TOP_LEVEL.to_string(),
        };

        if let Some(id) = present(body, "id").and_then(Value::as_str) {
            return move_group(realm, &parent_id, id).await;
        }

        let name = name_of(body).expect("validated and required");

        if sibling_named(&realm.id, &parent_id, &name, None).await? {
            return Ok(GroupOutcome::NameUsed);
        }

        if parent_id != TOP_LEVEL && Tree::load(&realm.id).await?.depth(&parent_id) >= MAX_DEPTH {
            return Ok(GroupOutcome::TooDeep);
        }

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

        Ok(GroupOutcome::Created(id))
    })
    .await;

    match saved {
        Err(error) if db::is_unique_violation(&error) => Ok(GroupOutcome::NameUsed),
        other => other,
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

    let parent_depth = if parent_id == TOP_LEVEL {
        0
    } else {
        tree.depth(parent_id)
    };

    if parent_depth + tree.height(&group.id) > MAX_DEPTH {
        return Ok(GroupOutcome::TooDeep);
    }

    let name = group.name.clone().unwrap_or_default();

    if sibling_named(&realm.id, parent_id, &name, Some(&group.id)).await? {
        return Ok(GroupOutcome::NameUsed);
    }

    db::table("keycloak_group")
        .filter(col("id").eq(group.id.as_str()))
        .update(values! { parent_group: parent_id })
        .await?;

    Ok(GroupOutcome::Saved)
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
pub async fn update_group(realm_id: &str, group_id: &str, body: &Map<String, Value>) -> laravel::Result<GroupOutcome> {
    let saved = db::transaction(async |_| {
        lock_realm(realm_id).await?;

        let Some(group) = group_in_realm(realm_id, group_id).await? else {
            return Ok(GroupOutcome::NotFound);
        };
        let new_name = name_of(body).filter(|name| Some(name.as_str()) != group.name.as_deref());

        if let Some(name) = &new_name {
            if sibling_named(realm_id, &group.parent_group, name, Some(&group.id)).await? {
                return Ok(GroupOutcome::NameUsed);
            }

            db::table("keycloak_group")
                .filter(col("id").eq(group.id.as_str()))
                .update(values! { name: name.as_str() })
                .await?;
        }

        if let Some(Value::Object(attributes)) = present(body, "attributes") {
            replace_attributes(&group.id, attributes).await?;
        }

        Ok(GroupOutcome::Saved)
    })
    .await;

    match saved {
        Err(error) if db::is_unique_violation(&error) => Ok(GroupOutcome::NameUsed),
        other => other,
    }
}

/// Deletes the group, every group below it, and the rows that belong to them. `purge` stops at
/// self-references, so each group goes on its own, deepest first. False when the group is already gone.
pub async fn delete_group(realm_id: &str, group_id: &str) -> laravel::Result<bool> {
    db::transaction(async |_| {
        lock_realm(realm_id).await?;

        if group_in_realm(realm_id, group_id).await?.is_none() {
            return Ok(false);
        }

        let tree = Tree::load(realm_id).await?;
        let mut doomed = tree.descendants(group_id);
        doomed.reverse();
        doomed.push(group_id.to_string());

        for id in &doomed {
            purge("keycloak_group", "id", id).await?;
        }

        Ok(true)
    })
    .await
}
