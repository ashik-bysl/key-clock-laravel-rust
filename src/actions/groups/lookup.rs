use crate::models::KeycloakGroup;

pub async fn group_in_realm(realm_id: &str, group_id: &str) -> laravel::Result<Option<KeycloakGroup>> {
    if group_id.contains('\0') {
        return Ok(None);
    }

    KeycloakGroup::query()
        .filter(KeycloakGroup::id.eq(group_id))
        .filter(KeycloakGroup::realm_id.eq(realm_id))
        .first()
        .await
}
