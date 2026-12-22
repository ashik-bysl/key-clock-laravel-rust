use app::actions::auth::keys::active_signing_key;
use app::actions::auth::password::set_password;
use app::actions::auth::seed::seed_admin;
use app::models::{Client, Realm, RealmAttribute, UserEntity};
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

async fn attribute(realm: &Realm, name: &str, value: &str) -> laravel::Result<()> {
    create!(RealmAttribute {
        name: name,
        realm_id: realm.id.clone(),
        value: value
    })
    .await?;

    Ok(())
}

#[laravel::test]
async fn listing_realms_requires_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.get("/admin/realms").await.assert_status(401);

    Ok(())
}

#[laravel::test]
async fn an_admin_lists_every_realm(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;

    let response = app.get("/admin/realms").token(&token).await;
    response.assert_status(200);

    let names: Vec<_> = response
        .json()
        .as_array()
        .expect("an array")
        .iter()
        .map(|realm| realm["realm"].clone())
        .collect();
    assert_eq!(names, vec![json!("acme"), json!("master")]);

    Ok(())
}

#[laravel::test]
async fn brief_representation_has_only_the_short_fields(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    attribute(&acme, "displayName", "Acme").await?;

    let response = app.get("/admin/realms?briefRepresentation=true").token(&token).await;
    response.assert_status(200);

    let realm = &response.json()[0];
    assert_eq!(realm["realm"], "acme");
    assert_eq!(realm["displayName"], "Acme");
    assert_eq!(realm["enabled"], true);
    assert!(realm["id"].is_string());
    assert!(realm.get("accessTokenLifespan").is_none());

    Ok(())
}

#[laravel::test]
async fn getting_a_realm_returns_its_top_level_fields(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    attribute(&acme, "displayName", "Acme").await?;
    laravel::db::table("realm")
        .filter(laravel::db::col("id").eq(acme.id.as_str()))
        .update(laravel::db::values! { access_token_lifespan: 300 })
        .await?;

    let response = app.get("/admin/realms/acme").token(&token).await;
    response.assert_status(200);

    let body = response.json();
    assert_eq!(body["id"], acme.id);
    assert_eq!(body["realm"], "acme");
    assert_eq!(body["accessTokenLifespan"], 300);
    assert_eq!(body["displayName"], "Acme");
    for hidden in ["users", "clients", "roles", "privateKey"] {
        assert!(body.get(hidden).is_none(), "{hidden} must not be returned");
    }

    Ok(())
}

#[laravel::test]
async fn attribute_backed_fields_keep_their_type(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    attribute(&acme, "bruteForceProtected", "true").await?;
    attribute(&acme, "failureFactor", "30").await?;
    attribute(&acme, "custom", "x").await?;

    let body = app.get("/admin/realms/acme").token(&token).await.json();

    assert_eq!(body["bruteForceProtected"], true);
    assert_eq!(body["failureFactor"], 30);
    assert_eq!(body["attributes"]["custom"], "x");
    assert!(body["attributes"].get("failureFactor").is_none());

    Ok(())
}

#[laravel::test]
async fn getting_a_realm_requires_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.get("/admin/realms/master").await.assert_status(401);

    Ok(())
}

#[laravel::test]
async fn an_unknown_realm_is_a_404(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;

    let response = app.get("/admin/realms/nope").token(&token).await;
    response.assert_status(404);
    assert!(response.json()["errorMessage"].is_string());

    Ok(())
}

#[laravel::test]
async fn creating_a_realm_requires_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.post("/admin/realms")
        .json(json!({ "realm": "acme" }))
        .await
        .assert_status(401);

    Ok(())
}

#[laravel::test]
async fn an_admin_creates_a_realm(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;

    let response = app
        .post("/admin/realms")
        .token(&token)
        .json(json!({ "realm": "acme", "enabled": true, "accessTokenLifespan": 300, "displayName": "Acme" }))
        .await;
    response.assert_status(201);
    response.assert_header("Location", &format!("{}/admin/realms/acme", laravel::config().app.url));

    let body = app.get("/admin/realms/acme").token(&token).await.json();
    assert_eq!(body["enabled"], true);
    assert_eq!(body["accessTokenLifespan"], 300);
    assert_eq!(body["displayName"], "Acme");

    let realm = Realm::first_where(Realm::name.eq("acme")).await?.expect("the realm");
    assert!(active_signing_key(&realm.id).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn a_new_realm_can_issue_tokens_once_it_has_a_client_and_user(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    app.post("/admin/realms")
        .token(&token)
        .json(json!({ "realm": "acme", "enabled": true }))
        .await
        .assert_status(201);
    let realm = Realm::first_where(Realm::name.eq("acme")).await?.expect("the realm");
    create!(Client {
        id: "client-1",
        client_id: "web",
        realm_id: realm.id.clone(),
        enabled: true,
        public_client: true,
        direct_access_grants_enabled: true,
        protocol: "openid-connect",
    })
    .await?;
    let user = create!(UserEntity {
        id: "user-1",
        username: "jo",
        realm_id: realm.id.clone(),
        enabled: true
    })
    .await?;
    set_password(&user.id, "secret").await?;

    app.post("/realms/acme/protocol/openid-connect/token")
        .form([
            ("grant_type", "password"),
            ("client_id", "web"),
            ("username", "jo"),
            ("password", "secret"),
        ])
        .await
        .assert_status(200);

    Ok(())
}

#[laravel::test]
async fn a_used_name_is_a_conflict(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    app.post("/admin/realms")
        .token(&token)
        .json(json!({ "realm": "acme" }))
        .await
        .assert_status(201);

    let response = app
        .post("/admin/realms")
        .token(&token)
        .json(json!({ "realm": "acme" }))
        .await;
    response.assert_status(409);
    assert!(response.json()["errorMessage"].is_string());
    assert_eq!(Realm::query().filter(Realm::name.eq("acme")).count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn invalid_bodies_are_rejected(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;

    for body in [
        json!([]),
        json!("x"),
        json!({}),
        json!({ "realm": "a", "enabled": "yes" }),
        json!({ "realm": 5 }),
    ] {
        let response = app.post("/admin/realms").token(&token).json(body.clone()).await;
        response.assert_status(400);
        assert!(response.json()["errorMessage"].is_string(), "no message for {body}");
    }

    assert_eq!(Realm::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_body_that_is_not_json_is_rejected(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;

    app.post("/admin/realms")
        .token(&token)
        .body("not json")
        .await
        .assert_status(400);

    Ok(())
}

#[laravel::test]
async fn names_with_a_slash_or_blank_are_rejected(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;

    for name in ["a/b", "", "   "] {
        app.post("/admin/realms")
            .token(&token)
            .json(json!({ "realm": name }))
            .await
            .assert_status(400);
    }

    assert_eq!(Realm::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn nested_collections_are_ignored_on_create(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;

    app.post("/admin/realms")
        .token(&token)
        .json(json!({ "realm": "acme", "users": [{ "username": "x" }], "clients": [{ "clientId": "c" }] }))
        .await
        .assert_status(201);

    assert_eq!(UserEntity::query().count().await?, 1);
    assert_eq!(Client::query().count().await?, 1);

    Ok(())
}
