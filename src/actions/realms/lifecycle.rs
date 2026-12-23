use std::future::Future;
use std::pin::Pin;

use laravel::db::{self, col, values};
use laravel::model::create;
use serde_json::{Map, Value};

use super::representation::write;
use crate::actions::auth::keys::create_signing_key;
use crate::models::Realm;

pub enum SaveOutcome {
    Saved,
    NameUsed,
}

pub async fn realm_by_name(name: &str) -> laravel::Result<Option<Realm>> {
    if name.contains('\0') {
        return Ok(None);
    }

    Realm::first_where(Realm::name.eq(name)).await
}

pub async fn create_realm(name: &str, body: &Map<String, Value>) -> laravel::Result<SaveOutcome> {
    let created = db::transaction(async |_| {
        if realm_by_name(name).await?.is_some() {
            return Ok(false);
        }

        let realm = create!(Realm {
            id: uuid::Uuid::new_v4().to_string(),
            name: name
        })
        .await?;
        write(&realm.id, body).await?;
        create_signing_key(&realm.id).await?;

        Ok(true)
    })
    .await;

    match created {
        Ok(true) => Ok(SaveOutcome::Saved),
        Ok(false) => Ok(SaveOutcome::NameUsed),
        Err(error) if error.to_string().contains("realm_name_key") => Ok(SaveOutcome::NameUsed),
        Err(error) => Err(error),
    }
}

pub async fn update_realm(realm: &Realm, body: &Map<String, Value>) -> laravel::Result<SaveOutcome> {
    let new_name = body
        .get("realm")
        .and_then(Value::as_str)
        .filter(|name| Some(*name) != realm.name.as_deref());

    if let Some(name) = new_name
        && realm_by_name(name).await?.is_some()
    {
        return Ok(SaveOutcome::NameUsed);
    }

    let updated = db::transaction(async |_| {
        if let Some(name) = new_name {
            db::table("realm")
                .filter(col("id").eq(realm.id.as_str()))
                .update(values! { name: name })
                .await?;
        }

        write(&realm.id, body).await
    })
    .await;

    match updated {
        Ok(()) => Ok(SaveOutcome::Saved),
        Err(error) if error.to_string().contains("realm_name_key") => Ok(SaveOutcome::NameUsed),
        Err(error) => Err(error),
    }
}

#[derive(db::FromRow)]
struct ForeignKey {
    child: String,
    child_column: String,
    parent: String,
    parent_column: String,
}

async fn foreign_keys() -> laravel::Result<Vec<ForeignKey>> {
    db::query!(
        "SELECT c.conrelid::regclass::text AS child, a.attname::text AS child_column,
                c.confrelid::regclass::text AS parent, af.attname::text AS parent_column
         FROM pg_constraint c
         JOIN pg_attribute a ON a.attrelid = c.conrelid AND a.attnum = c.conkey[1]
         JOIN pg_attribute af ON af.attrelid = c.confrelid AND af.attnum = c.confkey[1]
         WHERE c.contype = 'f' AND c.connamespace = 'public'::regnamespace"
    )
    .select_as::<ForeignKey>()
    .await
    .map(|mut keys| {
        keys.extend(
            LOGICAL_REFERENCES
                .iter()
                .map(|(child, child_column, parent, parent_column)| ForeignKey {
                    child: child.to_string(),
                    child_column: child_column.to_string(),
                    parent: parent.to_string(),
                    parent_column: parent_column.to_string(),
                }),
        );
        keys
    })
}

/// Holds the realm's row lock until the surrounding transaction ends, so group and role writes of one realm run one at a time.
/// Without it, two moves can each pass the cycle check and together make a cycle, and a child can land under a parent
/// that a concurrent delete is removing. False when the realm is already gone.
pub async fn lock_realm(realm_id: &str) -> laravel::Result<bool> {
    let found: Option<String> = db::table("realm")
        .filter(col("id").eq(realm_id))
        .lock_for_update()
        .value("id")
        .await?;

    Ok(found.is_some())
}

/// Columns that point at another table in Keycloak's model but carry no foreign key in the schema.
const LOGICAL_REFERENCES: &[(&str, &str, &str, &str)] = &[
    (
        "authenticator_config_entry",
        "authenticator_id",
        "authenticator_config",
        "id",
    ),
    (
        "required_action_config",
        "required_action_id",
        "required_action_provider",
        "id",
    ),
    ("client_auth_flow_bindings", "client_id", "client", "id"),
    ("client_scope_client", "client_id", "client", "id"),
    ("client_session", "client_id", "client", "id"),
    ("offline_client_session", "client_id", "client", "id"),
    ("user_consent", "client_id", "client", "id"),
    ("fed_user_consent", "client_id", "client", "id"),
    ("keycloak_role", "client", "client", "id"),
    ("user_group_membership", "group_id", "keycloak_group", "id"),
    ("fed_user_group_membership", "group_id", "keycloak_group", "id"),
    ("realm_default_groups", "group_id", "keycloak_group", "id"),
    ("client_scope_client", "scope_id", "client_scope", "id"),
    (
        "client_session_prot_mapper",
        "protocol_mapper_id",
        "protocol_mapper",
        "id",
    ),
    ("default_client_scope", "scope_id", "client_scope", "id"),
    ("user_consent_client_scope", "scope_id", "client_scope", "id"),
    ("fed_user_consent_cl_scope", "scope_id", "client_scope", "id"),
    ("fed_user_consent_cl_scope", "user_consent_id", "fed_user_consent", "id"),
    ("resource_server", "id", "client", "id"),
    ("user_role_mapping", "role_id", "keycloak_role", "id"),
    ("group_role_mapping", "role_id", "keycloak_role", "id"),
    ("fed_user_role_mapping", "role_id", "keycloak_role", "id"),
    ("scope_mapping", "role_id", "keycloak_role", "id"),
    ("client_scope_role_mapping", "role_id", "keycloak_role", "id"),
    ("client_session_role", "role_id", "keycloak_role", "id"),
];

async fn tables_with_realm_id() -> laravel::Result<Vec<String>> {
    db::query!(
        "SELECT c.relname::text FROM pg_attribute a
         JOIN pg_class c ON c.oid = a.attrelid
         WHERE c.relnamespace = 'public'::regnamespace AND c.relkind = 'r'
           AND a.attname = 'realm_id' AND NOT a.attisdropped AND c.relname <> 'realm'
         ORDER BY 1"
    )
    .select_as::<String>()
    .await
}

/// Deletes the rows of `table` where `column = value`, and every row that refers to them through a foreign key.
pub async fn purge(table: &str, column: &str, value: &str) -> laravel::Result<()> {
    db::transaction(async |_| {
        db::query!("SET CONSTRAINTS ALL DEFERRED").statement().await?;
        let keys = foreign_keys().await?;

        purge_rows(&keys, table, column, vec![value.to_string()], &mut Vec::new()).await
    })
    .await
}

type Purging<'a> = Pin<Box<dyn Future<Output = laravel::Result<()>> + Send + 'a>>;

fn purge_rows<'a>(
    keys: &'a [ForeignKey],
    table: &'a str,
    column: &'a str,
    values: Vec<String>,
    path: &'a mut Vec<String>,
) -> Purging<'a> {
    Box::pin(async move {
        for chunk in values.chunks(1000) {
            path.push(table.to_string());

            let children: Vec<&ForeignKey> = keys
                .iter()
                .filter(|key| key.parent == table && !path.contains(&key.child))
                .collect();

            for key in children {
                let ids: Vec<String> = db::table(table)
                    .filter(col(column).is_in(chunk))
                    .pluck(key.parent_column.as_str())
                    .await?;

                if !ids.is_empty() {
                    purge_rows(keys, &key.child, &key.child_column, ids, path).await?;
                }
            }

            path.pop();
            db::table(table).filter(col(column).is_in(chunk)).delete().await?;
        }

        Ok(())
    })
}

/// Removes every online and offline session of a realm, with their client sessions.
pub async fn purge_sessions(realm_id: &str) -> laravel::Result<()> {
    purge_sessions_where("realm_id", realm_id).await
}

/// Removes the sessions whose `column` (`realm_id` or `user_id`) equals `value`, with their client sessions.
pub async fn purge_sessions_where(column: &str, value: &str) -> laravel::Result<()> {
    let offline: Vec<String> = db::table("offline_user_session")
        .filter(col(column).eq(value))
        .pluck("user_session_id")
        .await?;

    for chunk in offline.chunks(1000) {
        db::table("offline_client_session")
            .filter(col("user_session_id").is_in(chunk))
            .delete()
            .await?;
    }

    purge("offline_user_session", column, value).await?;
    purge("user_session", column, value).await
}

/// Removes one session of the realm. Returns false when the realm has no such session.
pub async fn remove_session(realm_id: &str, session_id: &str, offline: bool) -> laravel::Result<bool> {
    let (table, column) = if offline {
        ("offline_user_session", "user_session_id")
    } else {
        ("user_session", "id")
    };

    let owned = db::table(table)
        .filter(col(column).eq(session_id))
        .filter(col("realm_id").eq(realm_id))
        .exists()
        .await?;

    if !owned {
        return Ok(false);
    }

    if offline {
        db::table("offline_client_session")
            .filter(col("user_session_id").eq(session_id))
            .delete()
            .await?;
    }

    purge(table, column, session_id).await?;

    Ok(true)
}

pub async fn delete_realm(realm_id: &str) -> laravel::Result<()> {
    db::transaction(async |_| {
        lock_realm(realm_id).await?;
        purge_sessions(realm_id).await?;

        for table in tables_with_realm_id().await? {
            purge(&table, "realm_id", realm_id).await?;
        }

        purge("realm", "id", realm_id).await
    })
    .await
}
