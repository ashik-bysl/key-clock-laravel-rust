use laravel::db;
use laravel::model::create;

use super::MASTER_REALM;
use super::keys::{active_signing_key, create_signing_key};
use super::password::set_password;
use crate::models::{Client, Credential, KeycloakRole, Realm, UserEntity, UserRoleMapping};

const CLIENT: &str = "admin-cli";
const USERNAME: &str = "admin";
const ROLE: &str = "admin";

pub struct SeededAdmin {
    pub realm_id: String,
    pub user_id: String,
    pub client_id: String,
}

pub async fn seed_admin(password: &str) -> laravel::Result<SeededAdmin> {
    db::transaction(async |_| seed(password).await).await
}

async fn seed(password: &str) -> laravel::Result<SeededAdmin> {
    let realm_id = match Realm::first_where(Realm::name.eq(MASTER_REALM)).await? {
        Some(realm) => realm.id,
        None => {
            create!(Realm {
                id: uuid::Uuid::new_v4().to_string(),
                name: MASTER_REALM,
                enabled: true,
                access_token_lifespan: 60,
            })
            .await?
            .id
        }
    };

    if active_signing_key(&realm_id).await?.is_none() {
        create_signing_key(&realm_id).await?;
    }

    let client_id = match Client::query()
        .filter(Client::realm_id.eq(realm_id.as_str()))
        .filter(Client::client_id.eq(CLIENT))
        .first()
        .await?
    {
        Some(client) => client.id,
        None => {
            create!(Client {
                id: uuid::Uuid::new_v4().to_string(),
                client_id: CLIENT,
                realm_id: realm_id.clone(),
                enabled: true,
                public_client: true,
                direct_access_grants_enabled: true,
                protocol: "openid-connect",
            })
            .await?
            .id
        }
    };

    let role_id = match KeycloakRole::query()
        .filter(KeycloakRole::realm_id.eq(realm_id.as_str()))
        .filter(KeycloakRole::name.eq(ROLE))
        .filter(KeycloakRole::client_role.eq(false))
        .first()
        .await?
    {
        Some(role) => role.id,
        None => {
            create!(KeycloakRole {
                id: uuid::Uuid::new_v4().to_string(),
                name: ROLE,
                realm_id: realm_id.clone(),
                realm: realm_id.clone(),
            })
            .await?
            .id
        }
    };

    let user_id = match UserEntity::query()
        .filter(UserEntity::realm_id.eq(realm_id.as_str()))
        .filter(UserEntity::username.eq(USERNAME))
        .first()
        .await?
    {
        Some(user) => user.id,
        None => {
            create!(UserEntity {
                id: uuid::Uuid::new_v4().to_string(),
                username: USERNAME,
                realm_id: realm_id.clone(),
                enabled: true,
            })
            .await?
            .id
        }
    };

    let has_password = Credential::query()
        .filter(Credential::user_id.eq(user_id.as_str()))
        .filter(Credential::r#type.eq("password"))
        .first()
        .await?;

    if has_password.is_none() {
        set_password(&user_id, password).await?;
    }

    let mapped = UserRoleMapping::query()
        .filter(UserRoleMapping::user_id.eq(user_id.as_str()))
        .filter(UserRoleMapping::role_id.eq(role_id.as_str()))
        .first()
        .await?;

    if mapped.is_none() {
        create!(UserRoleMapping {
            role_id: role_id.clone(),
            user_id: user_id.clone()
        })
        .await?;
    }

    Ok(SeededAdmin {
        realm_id,
        user_id,
        client_id,
    })
}
