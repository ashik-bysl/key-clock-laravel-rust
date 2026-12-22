use app::actions::auth::seed::seed_admin;
use app::models::{Client, Realm};
use laravel::db::{self, values};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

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

async fn client_row(realm: &Realm, id: &str, client_id: &str) -> laravel::Result<Client> {
    create!(Client {
        id: id,
        client_id: client_id,
        realm_id: realm.id.clone(),
        enabled: true,
        protocol: "openid-connect",
    })
    .await
}

fn client_path(realm: &str, id: &str) -> String {
    format!("/admin/realms/{realm}/clients/{id}")
}

#[laravel::test]
async fn reading_a_client_requires_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.get("/admin/realms/master/clients/x").await.assert_status(401);

    Ok(())
}

#[laravel::test]
async fn an_admin_gets_a_client(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    create!(Client {
        id: "c1",
        client_id: "web",
        realm_id: acme.id.clone(),
        name: "Web app",
        description: "The site",
        root_url: "https://root.example",
        base_url: "/app",
        management_url: "https://admin.example",
        enabled: true,
        standard_flow_enabled: true,
        public_client: true,
        full_scope_allowed: true,
        registration_token: "never-shown",
        protocol: "openid-connect",
    })
    .await?;
    db::table("redirect_uris")
        .insert(values! { client_id: "c1", value: "https://a.example/*" })
        .await?;
    db::table("web_origins")
        .insert(values! { client_id: "c1", value: "https://a.example" })
        .await?;
    db::table("client_attributes")
        .insert(values! { client_id: "c1", name: "pkce", value: "S256" })
        .await?;

    let response = app.get(client_path("acme", "c1")).token(&token).await;
    response.assert_status(200);
    let body = response.json();

    assert_eq!(body["id"], "c1");
    assert_eq!(body["clientId"], "web");
    assert_eq!(body["name"], "Web app");
    assert_eq!(body["description"], "The site");
    assert_eq!(body["rootUrl"], "https://root.example");
    assert_eq!(body["baseUrl"], "/app");
    assert_eq!(body["adminUrl"], "https://admin.example");
    assert_eq!(body["enabled"], true);
    assert_eq!(body["publicClient"], true);
    assert_eq!(body["standardFlowEnabled"], true);
    assert_eq!(body["implicitFlowEnabled"], false);
    assert_eq!(body["bearerOnly"], false);
    assert_eq!(body["protocol"], "openid-connect");
    assert_eq!(body["redirectUris"], json!(["https://a.example/*"]));
    assert_eq!(body["webOrigins"], json!(["https://a.example"]));
    assert_eq!(body["attributes"], json!({ "pkce": "S256" }));
    assert!(body.get("registrationToken").is_none());
    assert!(!response.text().contains("never-shown"));

    Ok(())
}

#[laravel::test]
async fn an_unknown_client_or_realm_is_a_404(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1", "web").await?;

    let response = app.get(client_path("acme", "nope")).token(&token).await;
    response.assert_status(404);
    assert_eq!(response.json()["errorMessage"], "Client not found.");

    let response = app.get(client_path("nope", "c1")).token(&token).await;
    response.assert_status(404);
    assert_eq!(response.json()["errorMessage"], "Realm not found.");

    app.get(client_path("acme", "a%00b"))
        .token(&token)
        .await
        .assert_status(404);

    Ok(())
}

#[laravel::test]
async fn a_client_of_another_realm_is_not_reachable(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;
    let other = realm_row("other").await?;
    client_row(&other, "c1", "web").await?;

    app.get(client_path("acme", "c1"))
        .token(&token)
        .await
        .assert_status(404);
    app.get(client_path("other", "c1"))
        .token(&token)
        .await
        .assert_status(200);

    Ok(())
}

#[laravel::test]
async fn secrets_follow_the_client_type(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    create!(Client {
        id: "pub",
        client_id: "pub",
        realm_id: acme.id.clone(),
        public_client: true,
        secret: "leftover",
    })
    .await?;
    create!(Client {
        id: "conf",
        client_id: "conf",
        realm_id: acme.id.clone(),
        secret: "s3cret",
    })
    .await?;

    let public = app.get(client_path("acme", "pub")).token(&token).await.json();
    assert!(public.get("secret").is_none());

    let confidential = app.get(client_path("acme", "conf")).token(&token).await.json();
    assert_eq!(confidential["secret"], "s3cret");

    Ok(())
}
