use app::actions::auth::seed::seed_admin;
use app::models::{Realm, RealmAttribute};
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
