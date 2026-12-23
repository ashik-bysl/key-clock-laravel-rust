use laravel::db::{self, col};

use super::owner::{Level, Owner};
use crate::models::KeycloakRole;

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
