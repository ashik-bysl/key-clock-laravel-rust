use std::collections::HashSet;

use laravel::db::{self, col, values};

use super::lookup::role_in_realm;
use crate::actions::realms::lifecycle::lock_realm;
use crate::models::{KeycloakRole, Realm};

pub enum CompositeOutcome {
    Done,
    NotFound,
    Cycle,
}

/// The direct children of the role, ordered by name.
pub async fn children(role_id: &str) -> laravel::Result<Vec<KeycloakRole>> {
    let ids = child_ids(&[role_id.to_string()]).await?;

    if ids.is_empty() {
        return Ok(Vec::new());
    }

    let mut roles = Vec::new();

    for chunk in ids.chunks(1000) {
        let found = db::table("keycloak_role")
            .filter(col("id").is_in(chunk))
            .get::<KeycloakRole>()
            .await?;

        roles.extend(found);
    }

    roles.sort_by(|a, b| (&a.name, &a.id).cmp(&(&b.name, &b.id)));

    Ok(roles)
}

pub async fn child_ids(parents: &[String]) -> laravel::Result<Vec<String>> {
    let mut found = Vec::new();

    for chunk in parents.chunks(1000) {
        let ids: Vec<String> = db::table("composite_role")
            .filter(col("composite").is_in(chunk))
            .pluck("child_role")
            .await?;

        found.extend(ids);
    }

    Ok(found)
}

/// True when `target` is one of `from` or can be reached from them through composites.
/// One descent for all starting points, level by level, with a visited set.
async fn reaches(from: &[String], target: &str) -> laravel::Result<bool> {
    let mut seen: HashSet<String> = from.iter().cloned().collect();
    let mut level: Vec<String> = seen.iter().cloned().collect();

    while !level.is_empty() {
        if level.iter().any(|id| id == target) {
            return Ok(true);
        }

        level = child_ids(&level)
            .await?
            .into_iter()
            .filter(|id| seen.insert(id.clone()))
            .collect();
    }

    Ok(false)
}

/// Every id must name a role of the realm, or nothing is returned.
async fn resolve(realm: &Realm, ids: &[String]) -> laravel::Result<Option<Vec<KeycloakRole>>> {
    let mut roles: Vec<KeycloakRole> = Vec::new();

    for id in ids {
        if roles.iter().any(|role| &role.id == id) {
            continue;
        }

        match role_in_realm(&realm.id, id).await? {
            Some(role) => roles.push(role),
            None => return Ok(None),
        }
    }

    Ok(Some(roles))
}

pub async fn add(realm: &Realm, role_id: &str, ids: &[String]) -> laravel::Result<CompositeOutcome> {
    db::transaction(async |_| {
        if !lock_realm(&realm.id).await? {
            return Ok(CompositeOutcome::NotFound);
        }

        let Some(parent) = role_in_realm(&realm.id, role_id).await? else {
            return Ok(CompositeOutcome::NotFound);
        };
        let Some(wanted) = resolve(realm, ids).await? else {
            return Ok(CompositeOutcome::NotFound);
        };

        let starts: Vec<String> = wanted.iter().map(|child| child.id.clone()).collect();

        if reaches(&starts, &parent.id).await? {
            return Ok(CompositeOutcome::Cycle);
        }

        let existing: HashSet<String> = child_ids(std::slice::from_ref(&parent.id)).await?.into_iter().collect();

        for child in wanted.iter().filter(|child| !existing.contains(&child.id)) {
            db::table("composite_role")
                .insert(values! { composite: parent.id.as_str(), child_role: child.id.as_str() })
                .await?;
        }

        Ok(CompositeOutcome::Done)
    })
    .await
}

pub async fn remove(realm: &Realm, role_id: &str, ids: &[String]) -> laravel::Result<CompositeOutcome> {
    db::transaction(async |_| {
        if !lock_realm(&realm.id).await? {
            return Ok(CompositeOutcome::NotFound);
        }

        let Some(parent) = role_in_realm(&realm.id, role_id).await? else {
            return Ok(CompositeOutcome::NotFound);
        };
        let Some(wanted) = resolve(realm, ids).await? else {
            return Ok(CompositeOutcome::NotFound);
        };
        let doomed: Vec<String> = wanted.into_iter().map(|role| role.id).collect();

        for chunk in doomed.chunks(1000) {
            db::table("composite_role")
                .filter(col("composite").eq(parent.id.as_str()))
                .filter(col("child_role").is_in(chunk))
                .delete()
                .await?;
        }

        Ok(CompositeOutcome::Done)
    })
    .await
}
