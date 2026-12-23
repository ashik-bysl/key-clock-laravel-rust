use std::collections::HashSet;

use laravel::db::{self, col, values};
use serde_json::Value;

use super::owner::{Level, Owner};
use crate::actions::clients::lookup::client_in_realm;
use crate::actions::groups::lookup::group_in_realm;
use crate::actions::realms::lifecycle::lock_realm;
use crate::actions::roles::lookup::role_in_realm;
use crate::actions::users::lookup::user_in_realm;
use crate::models::{KeycloakRole, Realm};

const MOST_ROLES: usize = 1000;

pub enum MappingOutcome {
    Done,
    NotFound(&'static str),
    Invalid(String),
}

/// Maps the listed roles; every role must exist at the level with that id and name, or nothing is added.
pub async fn add(realm: &Realm, owner: &Owner, level: &Level, body: &Value) -> laravel::Result<MappingOutcome> {
    let wanted = match listed(body) {
        Ok(wanted) => wanted,
        Err(message) => return Ok(MappingOutcome::Invalid(message)),
    };

    db::transaction(async |_| {
        let ids = match resolve(realm, owner, level, &wanted).await? {
            Ok(ids) => ids,
            Err(missing) => return Ok(MappingOutcome::NotFound(missing)),
        };

        let held: HashSet<String> = db::table(owner.table())
            .filter(col(owner.column()).eq(owner.id()))
            .filter(col("role_id").is_in(&ids))
            .pluck("role_id")
            .await?
            .into_iter()
            .collect();

        for id in ids.iter().filter(|id| !held.contains(*id)) {
            insert(owner, id).await?;
        }

        Ok(MappingOutcome::Done)
    })
    .await
}

/// Unmaps the listed roles; `None` (no body at all) unmaps every direct mapping of the level.
pub async fn remove(
    realm: &Realm,
    owner: &Owner,
    level: &Level,
    body: Option<&Value>,
) -> laravel::Result<MappingOutcome> {
    let wanted = match body.map(listed) {
        Some(Ok(wanted)) => Some(wanted),
        Some(Err(message)) => return Ok(MappingOutcome::Invalid(message)),
        None => None,
    };

    db::transaction(async |_| {
        let ids = match &wanted {
            Some(wanted) => match resolve(realm, owner, level, wanted).await? {
                Ok(ids) => ids,
                Err(missing) => return Ok(MappingOutcome::NotFound(missing)),
            },
            None => {
                if let Err(missing) = lock_and_check(realm, owner, level).await? {
                    return Ok(MappingOutcome::NotFound(missing));
                }

                roles(&realm.id, owner, level)
                    .await?
                    .into_iter()
                    .map(|role| role.id)
                    .collect()
            }
        };

        for chunk in ids.chunks(MOST_ROLES) {
            db::table(owner.table())
                .filter(col(owner.column()).eq(owner.id()))
                .filter(col("role_id").is_in(chunk))
                .delete()
                .await?;
        }

        Ok(MappingOutcome::Done)
    })
    .await
}

/// Locks the realm, then re-reads the owner and the client the level names.
async fn lock_and_check(realm: &Realm, owner: &Owner, level: &Level) -> laravel::Result<Result<(), &'static str>> {
    if !lock_realm(&realm.id).await? {
        return Ok(Err("Realm not found."));
    }

    let owner_found = match owner {
        Owner::User(id) => user_in_realm(&realm.id, id).await?.is_some(),
        Owner::Group(id) => group_in_realm(&realm.id, id).await?.is_some(),
    };

    if !owner_found {
        return Ok(Err(match owner {
            Owner::User(_) => "User not found.",
            Owner::Group(_) => "Group not found.",
        }));
    }

    if let Level::Client(uuid) = level {
        if client_in_realm(&realm.id, uuid).await?.is_none() {
            return Ok(Err("Client not found."));
        }
    }

    Ok(Ok(()))
}

/// Ids of the listed roles, each checked against the level, inside the realm lock.
async fn resolve(
    realm: &Realm,
    owner: &Owner,
    level: &Level,
    wanted: &[(String, String)],
) -> laravel::Result<Result<Vec<String>, &'static str>> {
    if let Err(missing) = lock_and_check(realm, owner, level).await? {
        return Ok(Err(missing));
    }

    let mut ids = Vec::new();

    for (id, name) in wanted {
        let Some(role) = role_in_realm(&realm.id, id).await? else {
            return Ok(Err("Role not found."));
        };

        let at_level = match level {
            Level::Realm => !role.client_role,
            Level::Client(uuid) => role.client_role && role.client.as_deref() == Some(uuid.as_str()),
        };

        if !at_level || role.name.as_deref() != Some(name.as_str()) {
            return Ok(Err("Role not found."));
        }

        if !ids.contains(&role.id) {
            ids.push(role.id);
        }
    }

    Ok(Ok(ids))
}

/// `(id, name)` of every entry; the body must be an array of at most 1000 role representations.
fn listed(body: &Value) -> Result<Vec<(String, String)>, String> {
    let Some(items) = body.as_array() else {
        return Err("The body must be a JSON array of roles.".to_string());
    };

    if items.len() > MOST_ROLES {
        return Err(format!("At most {MOST_ROLES} roles are allowed."));
    }

    items
        .iter()
        .map(|item| {
            let text = |key| item.get(key).and_then(Value::as_str).map(str::to_string);

            text("id")
                .zip(text("name"))
                .ok_or_else(|| "Every role needs an id and a name.".to_string())
        })
        .collect()
}

async fn insert(owner: &Owner, role_id: &str) -> laravel::Result<()> {
    let table = db::table(owner.table());

    match owner {
        Owner::User(id) => table.insert(values! { role_id: role_id, user_id: id.as_str() }).await?,
        Owner::Group(id) => {
            table
                .insert(values! { role_id: role_id, group_id: id.as_str() })
                .await?
        }
    };

    Ok(())
}

/// Roles of the level that are mapped directly to the owner, ordered by name.
pub async fn roles(realm_id: &str, owner: &Owner, level: &Level) -> laravel::Result<Vec<KeycloakRole>> {
    let query = KeycloakRole::query().filter(mapped(owner));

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

/// Client roles mapped directly to the owner, any client, ordered by name.
pub async fn client_roles(owner: &Owner) -> laravel::Result<Vec<KeycloakRole>> {
    KeycloakRole::query()
        .filter(mapped(owner))
        .filter(KeycloakRole::client_role.eq(true))
        .order_by("name")
        .order_by("id")
        .get()
        .await
}

fn mapped(owner: &Owner) -> db::Condition {
    let table = owner.table();

    db::exists(
        db::table(table)
            .filter(col(format!("{table}.role_id")).eq(col("keycloak_role.id")))
            .filter(col(format!("{table}.{}", owner.column())).eq(owner.id())),
    )
}
