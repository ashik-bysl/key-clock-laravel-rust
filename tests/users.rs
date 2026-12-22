use app::actions::auth::seed::seed_admin;
use app::models::{Realm, UserAttribute, UserEntity};
use laravel::model::create;
use laravel::testing::prelude::*;

const TOKEN_PATH: &str = "/realms/master/protocol/openid-connect/token";

async fn admin_token(app: &Application) -> laravel::Result<String> {
    seed_admin("password").await?;

    let response = app
        .post(TOKEN_PATH)
        .form([
            ("grant_type", "password"),
            ("client_id", "admin-cli"),
            ("username", "admin"),
            ("password", "password"),
        ])
        .await;
    response.assert_status(200);

    Ok(response.json()["access_token"]
        .as_str()
        .expect("an access token")
        .to_string())
}

async fn realm_row(name: &str) -> laravel::Result<Realm> {
    create!(Realm {
        id: format!("realm-{name}"),
        name: name,
        enabled: true
    })
    .await
}

async fn user_row(realm: &Realm, id: &str, username: &str) -> laravel::Result<UserEntity> {
    create!(UserEntity {
        id: id,
        username: username,
        realm_id: realm.id.clone(),
        enabled: true,
        email_constraint: uuid::Uuid::new_v4().to_string()
    })
    .await
}

async fn attribute(user_id: &str, name: &str, value: &str) -> laravel::Result<()> {
    create!(UserAttribute {
        id: uuid::Uuid::new_v4().to_string(),
        name: name,
        value: value,
        user_id: user_id
    })
    .await?;

    Ok(())
}

#[laravel::test]
async fn reading_a_user_requires_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.get("/admin/realms/master/users/x").await.assert_status(401);

    Ok(())
}

#[laravel::test]
async fn an_admin_gets_a_user(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    create!(UserEntity {
        id: "u1",
        username: "jo",
        email: "jo@example.com",
        first_name: "Jo",
        realm_id: acme.id.clone(),
        enabled: true,
        created_timestamp: 1_700_000_000_000_i64,
        email_constraint: "c1"
    })
    .await?;
    attribute("u1", "a", "1").await?;
    attribute("u1", "a", "2").await?;
    attribute("u1", "b", "x").await?;

    let response = app.get("/admin/realms/acme/users/u1").token(&token).await;
    response.assert_status(200);

    let body = response.json();
    assert_eq!(body["id"], "u1");
    assert_eq!(body["username"], "jo");
    assert_eq!(body["email"], "jo@example.com");
    assert_eq!(body["firstName"], "Jo");
    assert_eq!(body["enabled"], true);
    assert_eq!(body["emailVerified"], false);
    assert_eq!(body["createdTimestamp"], 1_700_000_000_000_i64);
    assert_eq!(body["attributes"]["b"], json!(["x"]));
    assert_eq!(body["attributes"]["a"].as_array().expect("two values").len(), 2);
    for hidden in ["credentials", "password", "secretData"] {
        assert!(body.get(hidden).is_none(), "{hidden} must not be returned");
    }

    Ok(())
}

#[laravel::test]
async fn an_unknown_user_or_realm_is_a_404(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;

    let response = app.get("/admin/realms/acme/users/nope").token(&token).await;
    response.assert_status(404);
    assert!(response.json()["errorMessage"].is_string());

    app.get("/admin/realms/nope/users/u1")
        .token(&token)
        .await
        .assert_status(404);

    Ok(())
}

#[laravel::test]
async fn a_user_of_another_realm_is_not_reachable(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;
    let other = realm_row("other").await?;
    user_row(&other, "u1", "jo").await?;

    app.get("/admin/realms/acme/users/u1")
        .token(&token)
        .await
        .assert_status(404);
    app.get("/admin/realms/acme/users/u1/unmanagedAttributes")
        .token(&token)
        .await
        .assert_status(404);
    app.get("/admin/realms/other/users/u1")
        .token(&token)
        .await
        .assert_status(200);

    Ok(())
}

#[laravel::test]
async fn unmanaged_attributes_lists_every_attribute(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    user_row(&acme, "u1", "jo").await?;
    attribute("u1", "b", "x").await?;

    app.get("/admin/realms/acme/users/u1/unmanagedAttributes")
        .await
        .assert_status(401);
    app.get("/admin/realms/acme/users/u1/unmanagedAttributes")
        .token(&token)
        .await
        .assert_status(200)
        .assert_json(json!({ "b": ["x"] }));
    app.get("/admin/realms/acme/users/nope/unmanagedAttributes")
        .token(&token)
        .await
        .assert_status(404);

    Ok(())
}
