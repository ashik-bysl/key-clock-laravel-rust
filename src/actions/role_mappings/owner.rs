use crate::actions::client_scopes::lookup::scope_in_realm;
use crate::actions::clients::lookup::client_in_realm;
use crate::actions::groups::lookup::group_in_realm;
use crate::actions::users::lookup::user_in_realm;

/// Who holds the mappings, by id: a user or a group (role mappings), a client or a client scope (scope mappings).
pub enum Owner {
    User(String),
    Group(String),
    Client(String),
    Scope(String),
}

/// Which roles a route is about: the realm's roles, or the roles of one client (by uuid).
pub enum Level {
    Realm,
    Client(String),
}

impl Owner {
    pub fn table(&self) -> &'static str {
        match self {
            Owner::User(_) => "user_role_mapping",
            Owner::Group(_) => "group_role_mapping",
            Owner::Client(_) => "scope_mapping",
            Owner::Scope(_) => "client_scope_role_mapping",
        }
    }

    pub fn column(&self) -> &'static str {
        match self {
            Owner::User(_) => "user_id",
            Owner::Group(_) => "group_id",
            Owner::Client(_) => "client_id",
            Owner::Scope(_) => "scope_id",
        }
    }

    pub fn id(&self) -> &str {
        match self {
            Owner::User(id) | Owner::Group(id) | Owner::Client(id) | Owner::Scope(id) => id,
        }
    }

    pub fn missing(&self) -> &'static str {
        match self {
            Owner::User(_) => "User not found.",
            Owner::Group(_) => "Group not found.",
            Owner::Client(_) => "Client not found.",
            Owner::Scope(_) => "Client scope not found.",
        }
    }

    pub async fn exists_in(&self, realm_id: &str) -> laravel::Result<bool> {
        Ok(match self {
            Owner::User(id) => user_in_realm(realm_id, id).await?.is_some(),
            Owner::Group(id) => group_in_realm(realm_id, id).await?.is_some(),
            Owner::Client(id) => client_in_realm(realm_id, id).await?.is_some(),
            Owner::Scope(id) => scope_in_realm(realm_id, id).await?.is_some(),
        })
    }
}

/// The client as an owner of scope mappings; `None` for a NUL id or a client of another realm.
pub async fn client_owner(realm_id: &str, id: &str) -> laravel::Result<Option<Owner>> {
    Ok(client_in_realm(realm_id, id)
        .await?
        .map(|client| Owner::Client(client.id)))
}

/// The client scope as an owner of scope mappings; `None` for a NUL id or a scope of another realm.
pub async fn scope_owner(realm_id: &str, id: &str) -> laravel::Result<Option<Owner>> {
    Ok(scope_in_realm(realm_id, id).await?.map(|scope| Owner::Scope(scope.id)))
}
