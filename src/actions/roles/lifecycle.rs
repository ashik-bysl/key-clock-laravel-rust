use laravel::db::{self, col, values};
use laravel::model::create;
use serde_json::{Map, Value};

use super::lookup::{role_in_realm, role_named};
use super::representation::{name_of, present, scalar_text};
use crate::actions::auth::MASTER_REALM;
use crate::actions::realms::lifecycle::{lock_realm, purge};
use crate::models::{Client, KeycloakRole, Realm};

const ADMIN_ROLE: &str = "admin";

pub enum RoleOutcome {
    Created(String),
    Saved,
    NameUsed,
    NotFound,
    Protected(&'static str),
}

/// Creates a realm role, or a role of `client`. Runs under the realm lock, which client and realm deletes also take.
pub async fn create_role(
    realm: &Realm,
    client: Option<&Client>,
    body: &Map<String, Value>,
) -> laravel::Result<RoleOutcome> {
    let name = name_of(body).expect("validated and required");
    let client_id = client.map(|client| client.id.as_str());

    let saved = db::transaction(async |_| {
        if !lock_realm(&realm.id).await? {
            return Ok(RoleOutcome::NotFound);
        }

        if let Some(client) = client {
            let still_there = Client::query()
                .filter(Client::id.eq(client.id.as_str()))
                .filter(Client::realm_id.eq(realm.id.as_str()))
                .first()
                .await?;

            if still_there.is_none() {
                return Ok(RoleOutcome::NotFound);
            }
        }

        if name_taken(&realm.id, client_id, &name, None).await? {
            return Ok(RoleOutcome::NameUsed);
        }

        let id = uuid::Uuid::new_v4().to_string();
        let description = present(body, "description")
            .and_then(Value::as_str)
            .filter(|text| !text.is_empty())
            .map(str::to_string);

        create!(KeycloakRole {
            id: id.clone(),
            name: name.clone(),
            description: description,
            client_role: client.is_some(),
            realm_id: realm.id.clone(),
            realm: client.is_none().then(|| realm.id.clone()),
            client: client_id.map(str::to_string),
            client_realm_constraint: client_id.unwrap_or(&realm.id).to_string()
        })
        .await?;

        if let Some(Value::Object(attributes)) = present(body, "attributes") {
            replace_attributes(&id, attributes).await?;
        }

        Ok(RoleOutcome::Created(name.clone()))
    })
    .await;

    match saved {
        Err(error) if db::is_unique_violation(&error) => Ok(RoleOutcome::NameUsed),
        other => other,
    }
}

async fn name_taken(realm_id: &str, client: Option<&str>, name: &str, own_id: Option<&str>) -> laravel::Result<bool> {
    Ok(role_named(realm_id, client, name)
        .await?
        .is_some_and(|role| Some(role.id.as_str()) != own_id))
}

pub async fn replace_attributes(role_id: &str, attributes: &Map<String, Value>) -> laravel::Result<()> {
    db::table("role_attribute")
        .filter(col("role_id").eq(role_id))
        .delete()
        .await?;

    for (name, value) in attributes {
        let items: Vec<&Value> = match value {
            Value::Array(items) => items.iter().collect(),
            single => vec![single],
        };

        for text in items.into_iter().filter_map(scalar_text) {
            db::table("role_attribute")
                .insert(values! { id: uuid::Uuid::new_v4().to_string(), role_id: role_id, name: name.as_str(), value: text })
                .await?;
        }
    }

    Ok(())
}

/// The token endpoint serves the admin through the master realm's `admin` role, so changing it would end all admin access.
fn is_admin_role(realm: &Realm, role: &KeycloakRole) -> bool {
    realm.name.as_deref() == Some(MASTER_REALM) && !role.client_role && role.name.as_deref() == Some(ADMIN_ROLE)
}

/// Changes the description and attributes the body carries, and renames the role when `name` differs.
pub async fn update_role(realm: &Realm, role_id: &str, body: &Map<String, Value>) -> laravel::Result<RoleOutcome> {
    let saved = db::transaction(async |_| {
        if !lock_realm(&realm.id).await? {
            return Ok(RoleOutcome::NotFound);
        }

        let Some(role) = role_in_realm(&realm.id, role_id).await? else {
            return Ok(RoleOutcome::NotFound);
        };
        let new_name = name_of(body).filter(|name| Some(name.as_str()) != role.name.as_deref());

        if let Some(name) = &new_name {
            if is_admin_role(realm, &role) {
                return Ok(RoleOutcome::Protected("Cannot rename the admin role."));
            }

            let container = role.client_role.then(|| role.client.clone().unwrap_or_default());

            if name_taken(&realm.id, container.as_deref(), name, Some(&role.id)).await? {
                return Ok(RoleOutcome::NameUsed);
            }

            db::table("keycloak_role")
                .filter(col("id").eq(role.id.as_str()))
                .update(values! { name: name.as_str() })
                .await?;
        }

        if let Some(description) = present(body, "description").and_then(Value::as_str) {
            let description = Some(description).filter(|text| !text.is_empty());

            db::table("keycloak_role")
                .filter(col("id").eq(role.id.as_str()))
                .update(values! { description: description })
                .await?;
        }

        if let Some(Value::Object(attributes)) = present(body, "attributes") {
            replace_attributes(&role.id, attributes).await?;
        }

        Ok(RoleOutcome::Saved)
    })
    .await;

    match saved {
        Err(error) if db::is_unique_violation(&error) => Ok(RoleOutcome::NameUsed),
        other => other,
    }
}

/// Deletes the role and every row that refers to it. `Saved` means it is gone.
pub async fn delete_role(realm: &Realm, role_id: &str) -> laravel::Result<RoleOutcome> {
    db::transaction(async |_| {
        if !lock_realm(&realm.id).await? {
            return Ok(RoleOutcome::NotFound);
        }

        let Some(role) = role_in_realm(&realm.id, role_id).await? else {
            return Ok(RoleOutcome::NotFound);
        };

        if is_admin_role(realm, &role) {
            return Ok(RoleOutcome::Protected("Cannot delete the admin role."));
        }

        if realm.default_role.as_deref() == Some(role.id.as_str()) {
            return Ok(RoleOutcome::Protected("Cannot delete the default role."));
        }

        purge("keycloak_role", "id", &role.id).await?;

        Ok(RoleOutcome::Saved)
    })
    .await
}
