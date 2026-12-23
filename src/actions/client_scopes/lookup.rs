use crate::models::ClientScope;

pub async fn scope_in_realm(realm_id: &str, scope_id: &str) -> laravel::Result<Option<ClientScope>> {
    if scope_id.contains('\0') {
        return Ok(None);
    }

    ClientScope::query()
        .filter(ClientScope::id.eq(scope_id))
        .filter(ClientScope::realm_id.eq(realm_id))
        .first()
        .await
}
