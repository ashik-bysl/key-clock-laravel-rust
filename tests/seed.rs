use app::actions::auth::keys::active_signing_key;
use app::actions::auth::password::check_password;
use app::actions::auth::roles::realm_role_names;
use app::actions::auth::seed::seed_admin;
use app::models::{Client, Component, Credential, KeycloakRole, Realm, UserEntity, UserRoleMapping};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn seeding_creates_the_master_realm_admin_user_and_client(_app: Application) -> laravel::Result<()> {
    let seeded = seed_admin("password").await?;

    let realm = Realm::first_where(Realm::name.eq("master"))
        .await?
        .expect("master realm");
    assert_eq!(realm.id, seeded.realm_id);
    assert!(realm.enabled);

    let user = UserEntity::first_where(UserEntity::username.eq("admin"))
        .await?
        .expect("admin user");
    assert_eq!(user.id, seeded.user_id);
    assert!(user.enabled);
    assert_eq!(user.realm_id.as_deref(), Some(realm.id.as_str()));
    assert!(check_password(&user.id, "password").await?);

    let client = Client::first_where(Client::client_id.eq("admin-cli"))
        .await?
        .expect("admin-cli client");
    assert_eq!(client.id, seeded.client_id);
    assert!(client.enabled && client.public_client && client.direct_access_grants_enabled);
    assert!(client.secret.is_none());

    assert_eq!(realm_role_names(&user.id).await?, vec!["admin"]);
    assert!(active_signing_key(&realm.id).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn seeding_twice_creates_no_duplicates(_app: Application) -> laravel::Result<()> {
    let first = seed_admin("password").await?;
    let second = seed_admin("another password").await?;

    assert_eq!(first.realm_id, second.realm_id);
    assert_eq!(first.user_id, second.user_id);
    assert_eq!(first.client_id, second.client_id);

    assert_eq!(Realm::query().count().await?, 1);
    assert_eq!(UserEntity::query().count().await?, 1);
    assert_eq!(Client::query().count().await?, 1);
    assert_eq!(KeycloakRole::query().count().await?, 1);
    assert_eq!(UserRoleMapping::query().count().await?, 1);
    assert_eq!(Component::query().count().await?, 1);

    assert!(check_password(&first.user_id, "password").await?);
    assert!(!check_password(&first.user_id, "another password").await?);

    Ok(())
}

#[laravel::test]
async fn seeding_gives_an_admin_without_a_password_one(_app: Application) -> laravel::Result<()> {
    let first = seed_admin("password").await?;
    Credential::query()
        .filter(Credential::user_id.eq(first.user_id.as_str()))
        .delete()
        .await?;

    seed_admin("fresh password").await?;

    assert!(check_password(&first.user_id, "fresh password").await?);

    Ok(())
}

#[laravel::test]
async fn seeding_ignores_a_client_role_named_admin(_app: Application) -> laravel::Result<()> {
    let realm = create!(Realm {
        id: "realm-master",
        name: "master",
        enabled: true
    })
    .await?;
    create!(KeycloakRole {
        id: "client-admin",
        name: "admin",
        client_role: true,
        realm_id: realm.id.clone()
    })
    .await?;

    let seeded = seed_admin("password").await?;

    assert_eq!(realm_role_names(&seeded.user_id).await?, vec!["admin"]);
    let realm_roles = KeycloakRole::query()
        .filter(KeycloakRole::realm_id.eq(realm.id.as_str()))
        .filter(KeycloakRole::client_role.eq(false))
        .count()
        .await?;
    assert_eq!(realm_roles, 1);

    Ok(())
}
