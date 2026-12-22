use crate::models::Client;

pub async fn client_in_realm(realm_id: &str, client_uuid: &str) -> laravel::Result<Option<Client>> {
    if client_uuid.contains('\0') {
        return Ok(None);
    }

    Client::query()
        .filter(Client::id.eq(client_uuid))
        .filter(Client::realm_id.eq(realm_id))
        .first()
        .await
}
