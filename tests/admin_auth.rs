use app::actions::auth::keys::{SigningKey, active_signing_key, create_signing_key};
use app::actions::auth::password::set_password;
use app::actions::auth::seed::seed_admin;
use app::actions::auth::token::{AccessClaims, RealmAccess, issue, issuer};
use app::models::{Credential, KeycloakRole, Realm, UserEntity, UserRoleMapping};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

const TOKEN_PATH: &str = "/realms/master/protocol/openid-connect/token";

async fn token_for(app: &Application, username: &str, password: &str) -> String {
    let response = app
        .post(TOKEN_PATH)
        .form([
            ("grant_type", "password"),
            ("client_id", "admin-cli"),
            ("username", username),
            ("password", password),
        ])
        .await;

    response.assert_status(200);

    response.json()["access_token"]
        .as_str()
        .expect("an access token")
        .to_string()
}

fn claims(realm: &str, exp: i64) -> AccessClaims {
    AccessClaims {
        iss: issuer(realm),
        sub: "user-1".to_string(),
        azp: "admin-cli".to_string(),
        exp,
        iat: 1_700_000_000,
        jti: "jti-1".to_string(),
        preferred_username: "admin".to_string(),
        realm_access: RealmAccess {
            roles: vec!["admin".to_string()],
        },
    }
}

fn in_one_hour() -> i64 {
    jsonwebtoken::get_current_timestamp() as i64 + 3600
}

async fn other_realm_key(name: &str) -> laravel::Result<SigningKey> {
    let realm = create!(Realm {
        id: format!("realm-{name}"),
        name: name,
        enabled: true
    })
    .await?;

    create_signing_key(&realm.id).await
}

#[laravel::test]
async fn a_request_without_a_token_is_unauthorized(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.get("/admin/whoami")
        .await
        .assert_status(401)
        .assert_header("WWW-Authenticate", "Bearer");

    Ok(())
}

#[laravel::test]
async fn an_admin_token_is_accepted(app: Application) -> laravel::Result<()> {
    let seeded = seed_admin("password").await?;
    let token = token_for(&app, "admin", "password").await;

    app.get("/admin/whoami")
        .token(&token)
        .await
        .assert_status(200)
        .assert_json(json!({ "sub": seeded.user_id, "preferred_username": "admin", "roles": ["admin"] }));

    Ok(())
}

#[laravel::test]
async fn an_expired_token_is_rejected(app: Application) -> laravel::Result<()> {
    let seeded = seed_admin("password").await?;
    let key = active_signing_key(&seeded.realm_id).await?.expect("a signing key");
    let token = issue(&key, &claims("master", 1_000))?;

    app.get("/admin/whoami")
        .token(&token)
        .await
        .assert_status(401)
        .assert_header("WWW-Authenticate", "Bearer");

    Ok(())
}

#[laravel::test]
async fn a_token_from_another_key_is_rejected(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;
    let stranger = other_realm_key("stranger").await?;
    let token = issue(&stranger, &claims("master", in_one_hour()))?;

    app.get("/admin/whoami")
        .token(&token)
        .await
        .assert_status(401)
        .assert_header("WWW-Authenticate", "Bearer");

    Ok(())
}

#[laravel::test]
async fn a_token_from_another_realm_is_rejected(app: Application) -> laravel::Result<()> {
    let seeded = seed_admin("password").await?;
    let key = active_signing_key(&seeded.realm_id).await?.expect("a signing key");
    let token = issue(&key, &claims("other", in_one_hour()))?;

    app.get("/admin/whoami")
        .token(&token)
        .await
        .assert_status(401)
        .assert_header("WWW-Authenticate", "Bearer");

    Ok(())
}

#[laravel::test]
async fn a_user_without_the_admin_role_is_forbidden(app: Application) -> laravel::Result<()> {
    let seeded = seed_admin("password").await?;
    let user = create!(UserEntity {
        id: "user-plain",
        username: "plain",
        realm_id: seeded.realm_id,
        enabled: true
    })
    .await?;
    set_password(&user.id, "plain-pass").await?;
    let token = token_for(&app, "plain", "plain-pass").await;

    app.get("/admin/whoami").token(&token).await.assert_status(403);

    Ok(())
}

#[laravel::test]
async fn a_disabled_admin_is_rejected(app: Application) -> laravel::Result<()> {
    let seeded = seed_admin("password").await?;
    let token = token_for(&app, "admin", "password").await;
    let mut user = UserEntity::find_or_fail(seeded.user_id.as_str()).await?;
    update!(user { enabled: false }).await?;

    app.get("/admin/whoami")
        .token(&token)
        .await
        .assert_status(401)
        .assert_header("WWW-Authenticate", "Bearer");

    Ok(())
}

#[laravel::test]
async fn a_deleted_admin_is_rejected(app: Application) -> laravel::Result<()> {
    let seeded = seed_admin("password").await?;
    let token = token_for(&app, "admin", "password").await;
    UserRoleMapping::query()
        .filter(UserRoleMapping::user_id.eq(seeded.user_id.as_str()))
        .delete()
        .await?;
    Credential::query()
        .filter(Credential::user_id.eq(seeded.user_id.as_str()))
        .delete()
        .await?;
    UserEntity::query()
        .filter(UserEntity::id.eq(seeded.user_id.as_str()))
        .delete()
        .await?;

    app.get("/admin/whoami")
        .token(&token)
        .await
        .assert_status(401)
        .assert_header("WWW-Authenticate", "Bearer");

    Ok(())
}

#[laravel::test]
async fn a_token_from_a_disabled_master_realm_is_rejected(app: Application) -> laravel::Result<()> {
    let seeded = seed_admin("password").await?;
    let token = token_for(&app, "admin", "password").await;
    let mut realm = Realm::find_or_fail(seeded.realm_id.as_str()).await?;
    update!(realm { enabled: false }).await?;

    app.get("/admin/whoami")
        .token(&token)
        .await
        .assert_status(401)
        .assert_header("WWW-Authenticate", "Bearer");

    Ok(())
}

#[laravel::test]
async fn a_role_from_another_realm_does_not_make_an_admin(app: Application) -> laravel::Result<()> {
    let seeded = seed_admin("password").await?;
    let other = create!(Realm {
        id: "realm-other",
        name: "other",
        enabled: true
    })
    .await?;
    let foreign_admin = create!(KeycloakRole {
        id: "foreign-admin",
        name: "admin",
        realm_id: other.id.clone()
    })
    .await?;
    let user = create!(UserEntity {
        id: "plain-user",
        username: "plain",
        realm_id: seeded.realm_id.clone(),
        enabled: true
    })
    .await?;
    set_password(&user.id, "password").await?;
    create!(UserRoleMapping {
        role_id: foreign_admin.id.clone(),
        user_id: user.id.clone()
    })
    .await?;
    let token = token_for(&app, "plain", "password").await;

    app.get("/admin/whoami").token(&token).await.assert_status(403);

    Ok(())
}
