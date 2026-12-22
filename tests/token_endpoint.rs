use app::actions::auth::keys::active_signing_key;
use app::actions::auth::password::set_password;
use app::actions::auth::seed::{SeededAdmin, seed_admin};
use app::actions::auth::token::{issuer, verify};
use app::models::{Client, UserEntity};
use laravel::model::create;
use laravel::testing::prelude::*;

const PATH: &str = "/realms/master/protocol/openid-connect/token";

fn password_grant<'a>(client: &'a str, username: &'a str, password: &'a str) -> [(&'a str, &'a str); 4] {
    [
        ("grant_type", "password"),
        ("client_id", client),
        ("username", username),
        ("password", password),
    ]
}

fn invalid_grant() -> serde_json::Value {
    json!({ "error": "invalid_grant", "error_description": "Invalid user credentials" })
}

#[laravel::test]
async fn the_admin_can_get_a_token(app: Application) -> laravel::Result<()> {
    let seeded = seed_admin("password").await?;

    let response = app
        .post(PATH)
        .form(password_grant("admin-cli", "admin", "password"))
        .await;

    response
        .assert_status(200)
        .assert_header("Cache-Control", "no-store")
        .assert_json_path("token_type", "Bearer");
    let body = response.json();
    assert_eq!(body["expires_in"], 60);

    let key = active_signing_key(&seeded.realm_id).await?.expect("a signing key");
    let claims =
        verify(&key, &issuer("master"), body["access_token"].as_str().expect("a token")).expect("a valid token");
    assert_eq!(claims.sub, seeded.user_id);
    assert_eq!(claims.azp, "admin-cli");
    assert_eq!(claims.preferred_username, "admin");
    assert_eq!(claims.realm_access.roles, vec!["admin"]);
    assert!(body.get("refresh_token").is_none());

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_rejected(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.post(PATH)
        .form(password_grant("admin-cli", "admin", "nope"))
        .await
        .assert_status(401)
        .assert_json(invalid_grant());

    Ok(())
}

#[laravel::test]
async fn an_unknown_user_is_rejected(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.post(PATH)
        .form(password_grant("admin-cli", "ghost", "password"))
        .await
        .assert_status(401)
        .assert_json(invalid_grant());

    Ok(())
}

#[laravel::test]
async fn an_unknown_realm_is_rejected(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.post("/realms/nowhere/protocol/openid-connect/token")
        .form(password_grant("admin-cli", "admin", "password"))
        .await
        .assert_status(401)
        .assert_json(invalid_grant());

    Ok(())
}

#[laravel::test]
async fn an_unknown_client_is_rejected(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.post(PATH)
        .form(password_grant("no-such-client", "admin", "password"))
        .await
        .assert_status(401)
        .assert_json(invalid_grant());

    Ok(())
}

#[laravel::test]
async fn a_disabled_user_is_rejected(app: Application) -> laravel::Result<()> {
    let SeededAdmin { realm_id, .. } = seed_admin("password").await?;
    let user = create!(UserEntity {
        id: "user-off",
        username: "off",
        realm_id: realm_id,
        enabled: false
    })
    .await?;
    set_password(&user.id, "password").await?;

    app.post(PATH)
        .form(password_grant("admin-cli", "off", "password"))
        .await
        .assert_status(401)
        .assert_json(invalid_grant());

    Ok(())
}

#[laravel::test]
async fn a_confidential_client_is_rejected(app: Application) -> laravel::Result<()> {
    let SeededAdmin { realm_id, .. } = seed_admin("password").await?;
    create!(Client {
        id: "client-secret",
        client_id: "confidential",
        realm_id: realm_id,
        enabled: true,
        public_client: false,
        direct_access_grants_enabled: true,
        secret: "s3cret",
    })
    .await?;

    app.post(PATH)
        .form(password_grant("confidential", "admin", "password"))
        .await
        .assert_status(401)
        .assert_json_path("error", "invalid_client");

    Ok(())
}

#[laravel::test]
async fn a_missing_field_is_a_bad_request(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.post(PATH)
        .form([
            ("grant_type", "password"),
            ("client_id", "admin-cli"),
            ("username", "admin"),
        ])
        .await
        .assert_status(400)
        .assert_json_path("error", "invalid_request");

    Ok(())
}

#[laravel::test]
async fn another_grant_type_is_unsupported(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.post(PATH)
        .form([("grant_type", "client_credentials"), ("client_id", "admin-cli")])
        .await
        .assert_status(400)
        .assert_json_path("error", "unsupported_grant_type");

    Ok(())
}

#[laravel::test]
async fn a_client_without_direct_access_grants_is_rejected(app: Application) -> laravel::Result<()> {
    let SeededAdmin { realm_id, .. } = seed_admin("password").await?;
    create!(Client {
        id: "client-no-grant",
        client_id: "browser-only",
        realm_id: realm_id,
        enabled: true,
        public_client: true,
        direct_access_grants_enabled: false,
    })
    .await?;

    app.post(PATH)
        .form(password_grant("browser-only", "admin", "password"))
        .await
        .assert_status(401)
        .assert_json_path("error", "invalid_client");

    Ok(())
}

#[laravel::test]
async fn token_attempts_are_throttled(app: Application) -> laravel::Result<()> {
    for _ in 0..10 {
        app.post(PATH)
            .form([("grant_type", "password")])
            .await
            .assert_status(400);
    }

    app.post(PATH)
        .form([("grant_type", "password")])
        .await
        .assert_status(429);

    Ok(())
}
