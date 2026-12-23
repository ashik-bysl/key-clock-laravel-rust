use crate::models::{Client, KeycloakRole};

/// The role called `name` in the realm (`client` is `None`) or in one client of it.
pub async fn role_named(realm_id: &str, client: Option<&str>, name: &str) -> laravel::Result<Option<KeycloakRole>> {
    if name.contains('\0') {
        return Ok(None);
    }

    let query = KeycloakRole::query().filter(KeycloakRole::name.eq(name));

    match client {
        Some(client) => {
            query
                .filter(KeycloakRole::client_role.eq(true))
                .filter(KeycloakRole::client.eq(client))
                .first()
                .await
        }
        None => {
            query
                .filter(KeycloakRole::client_role.eq(false))
                .filter(KeycloakRole::realm_id.eq(realm_id))
                .first()
                .await
        }
    }
}

/// Any role of the realm, realm or client role, by id.
pub async fn role_in_realm(realm_id: &str, role_id: &str) -> laravel::Result<Option<KeycloakRole>> {
    if role_id.contains('\0') {
        return Ok(None);
    }

    let Some(role) = KeycloakRole::first_where(KeycloakRole::id.eq(role_id)).await? else {
        return Ok(None);
    };

    let inside = match (role.client_role, role.client.as_deref()) {
        (true, Some(client)) => Client::query()
            .filter(Client::id.eq(client))
            .filter(Client::realm_id.eq(realm_id))
            .first()
            .await?
            .is_some(),
        (true, None) => false,
        (false, _) => role.realm_id.as_deref() == Some(realm_id),
    };

    Ok(inside.then_some(role))
}
