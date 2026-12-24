use std::collections::HashSet;

use laravel::db::{self, col};

use super::owner::{Level, Owner};
use crate::actions::groups::tree::{MAX_DEPTH, Tree};
use crate::actions::roles::composites::child_ids;
use crate::models::KeycloakRole;

/// Roles of the level the owner has: mapped to it, to its groups or their ancestors, or inside a composite of those.
/// A client also has its own roles in scope, and with full scope every role.
pub async fn roles(realm_id: &str, owner: &Owner, level: &Level) -> laravel::Result<Vec<KeycloakRole>> {
    if let Owner::Client(id) = owner
        && has_full_scope(id).await?
    {
        return at_level(realm_id, level).await;
    }

    let have = effective_ids(realm_id, owner, true).await?;

    Ok(at_level(realm_id, level)
        .await?
        .into_iter()
        .filter(|role| have.contains(&role.id))
        .collect())
}

/// Roles of the level the owner does not have, effective roles included.
pub async fn assignable(realm_id: &str, owner: &Owner, level: &Level) -> laravel::Result<Vec<KeycloakRole>> {
    let have = effective_ids(realm_id, owner, false).await?;

    Ok(at_level(realm_id, level)
        .await?
        .into_iter()
        .filter(|role| !have.contains(&role.id))
        .collect())
}

async fn at_level(realm_id: &str, level: &Level) -> laravel::Result<Vec<KeycloakRole>> {
    let query = KeycloakRole::query();

    match level {
        Level::Realm => {
            query
                .filter(KeycloakRole::client_role.eq(false))
                .filter(KeycloakRole::realm_id.eq(realm_id))
                .order_by("name")
                .order_by("id")
                .get()
                .await
        }
        Level::Client(client) => {
            query
                .filter(KeycloakRole::client_role.eq(true))
                .filter(KeycloakRole::client.eq(client.as_str()))
                .order_by("name")
                .order_by("id")
                .get()
                .await
        }
    }
}

/// Ids of every role the owner has at any level: direct, through groups, then through composites.
async fn effective_ids(realm_id: &str, owner: &Owner, own_roles: bool) -> laravel::Result<HashSet<String>> {
    let mut seen: HashSet<String> = pluck_roles(owner.table(), owner.column(), &[owner.id().to_string()])
        .await?
        .into_iter()
        .collect();

    if let Owner::Client(id) = owner
        && own_roles
    {
        let own: Vec<String> = db::table("keycloak_role")
            .filter(col("client_role").eq(true))
            .filter(col("client").eq(id.as_str()))
            .pluck("id")
            .await?;

        seen.extend(own);
    }

    let groups = group_chain(realm_id, owner).await?;

    if !groups.is_empty() {
        seen.extend(pluck_roles("group_role_mapping", "group_id", &groups).await?);
    }

    let mut level: Vec<String> = seen.iter().cloned().collect();

    while !level.is_empty() {
        level = child_ids(&level)
            .await?
            .into_iter()
            .filter(|id| seen.insert(id.clone()))
            .collect();
    }

    Ok(seen)
}

/// The groups whose roles the owner inherits: its groups and every ancestor of them.
async fn group_chain(realm_id: &str, owner: &Owner) -> laravel::Result<Vec<String>> {
    let starts: Vec<String> = match owner {
        Owner::User(id) => {
            db::table("user_group_membership")
                .filter(col("user_id").eq(id.as_str()))
                .pluck("group_id")
                .await?
        }
        Owner::Group(id) => vec![id.clone()],
        Owner::Client(_) | Owner::Scope(_) => Vec::new(),
    };

    if starts.is_empty() {
        return Ok(Vec::new());
    }

    let tree = Tree::load(realm_id).await?;
    let mut chain: HashSet<String> = HashSet::new();

    for start in starts {
        let mut next = Some(start);

        for _ in 0..=MAX_DEPTH {
            let Some(id) = next else { break };

            if tree.get(&id).is_none() || !chain.insert(id.clone()) {
                break;
            }

            next = tree.parent_id(&id).map(str::to_string);
        }
    }

    // A group owner's own direct mappings are already counted.
    if let Owner::Group(id) = owner {
        chain.remove(id);
    }

    Ok(chain.into_iter().collect())
}

async fn pluck_roles(table: &str, column: &str, owners: &[String]) -> laravel::Result<Vec<String>> {
    let mut found = Vec::new();

    for chunk in owners.chunks(1000) {
        let ids: Vec<String> = db::table(table)
            .filter(col(column).is_in(chunk))
            .pluck("role_id")
            .await?;

        found.extend(ids);
    }

    Ok(found)
}

async fn has_full_scope(client_id: &str) -> laravel::Result<bool> {
    db::table("client")
        .filter(col("id").eq(client_id))
        .filter(col("full_scope_allowed").eq(true))
        .exists()
        .await
}
