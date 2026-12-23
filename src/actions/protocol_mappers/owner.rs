use crate::actions::client_scopes::lookup::scope_in_realm;
use crate::actions::clients::lookup::client_in_realm;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OwnerKind {
    Client,
    Scope,
}

impl OwnerKind {
    pub fn column(self) -> &'static str {
        match self {
            Self::Client => "client_id",
            Self::Scope => "client_scope_id",
        }
    }

    pub fn missing(self) -> &'static str {
        match self {
            Self::Client => "Client not found.",
            Self::Scope => "Client scope not found.",
        }
    }
}

pub struct Owner {
    pub kind: OwnerKind,
    pub id: String,
    pub protocol: String,
}

pub async fn client_owner(realm_id: &str, id: &str) -> laravel::Result<Option<Owner>> {
    Ok(client_in_realm(realm_id, id).await?.map(|client| Owner {
        kind: OwnerKind::Client,
        protocol: client.protocol.unwrap_or_else(|| "openid-connect".to_string()),
        id: client.id,
    }))
}

pub async fn scope_owner(realm_id: &str, id: &str) -> laravel::Result<Option<Owner>> {
    Ok(scope_in_realm(realm_id, id).await?.map(|scope| Owner {
        kind: OwnerKind::Scope,
        protocol: scope.protocol.unwrap_or_else(|| "openid-connect".to_string()),
        id: scope.id,
    }))
}

pub async fn find_owner(realm_id: &str, kind: OwnerKind, id: &str) -> laravel::Result<Option<Owner>> {
    match kind {
        OwnerKind::Client => client_owner(realm_id, id).await,
        OwnerKind::Scope => scope_owner(realm_id, id).await,
    }
}
