use app::actions::auth::seed::seed_admin;
use app::models::{ClientScope, Realm};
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

async fn scope_row(realm: &Realm, id: &str, name: &str) -> laravel::Result<ClientScope> {
    create!(ClientScope {
        id: id,
        name: name,
        realm_id: realm.id.clone(),
        protocol: "openid-connect"
    })
    .await
}

async fn scope_attribute(scope: &str, name: &str, value: &str) -> laravel::Result<()> {
    db::table("client_scope_attributes")
        .insert(values! { scope_id: scope, name: name, value: value })
        .await?;

    Ok(())
}

async fn mapper(scope: &str, id: &str, name: &str) -> laravel::Result<()> {
    db::table("protocol_mapper")
        .insert(values! {
            id: id,
            name: name,
            protocol: "openid-connect",
            protocol_mapper_name: "oidc-usermodel-property-mapper",
            client_scope_id: scope
        })
        .await?;

    Ok(())
}

#[laravel::test]
async fn client_scope_routes_require_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    for path in [
        "/admin/realms/master/client-scopes",
        "/admin/realms/master/client-scopes/s1",
        "/admin/realms/master/client-templates",
        "/admin/realms/master/client-templates/s1",
    ] {
        app.get(path).await.assert_status(401);
    }

    Ok(())
}

#[laravel::test]
async fn an_admin_lists_client_scopes(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    scope_row(&acme, "s1", "profile").await?;
    scope_row(&acme, "s2", "email").await?;
    scope_row(&other, "s3", "outsider").await?;
    scope_attribute("s1", "display.on.consent.screen", "true").await?;
    mapper("s1", "m2", "username").await?;
    mapper("s1", "m1", "family name").await?;
    db::table("protocol_mapper_config")
        .insert(values! { protocol_mapper_id: "m1", name: "claim.name", value: "family_name" })
        .await?;

    let response = app.get("/admin/realms/acme/client-scopes").token(&token).await;
    response.assert_status(200);
    let scopes = response.json();
    let scopes = scopes.as_array().expect("a list");

    assert_eq!(scopes.len(), 2);
    assert_eq!(scopes[0]["name"], "email");
    assert_eq!(scopes[0]["attributes"], json!({}));
    assert!(scopes[0].get("protocolMappers").is_none());
    assert!(scopes[0].get("description").is_none());

    assert_eq!(scopes[1]["id"], "s1");
    assert_eq!(scopes[1]["protocol"], "openid-connect");
    assert_eq!(scopes[1]["attributes"]["display.on.consent.screen"], "true");
    let mappers = scopes[1]["protocolMappers"].as_array().expect("mappers");
    assert_eq!(mappers.len(), 2);
    assert_eq!(mappers[0]["name"], "family name");
    assert_eq!(mappers[0]["id"], "m1");
    assert_eq!(mappers[0]["protocolMapper"], "oidc-usermodel-property-mapper");
    assert_eq!(mappers[0]["consentRequired"], false);
    assert_eq!(mappers[0]["config"], json!({"claim.name": "family_name"}));
    assert_eq!(mappers[1]["config"], json!({}));

    Ok(())
}

#[laravel::test]
async fn an_admin_gets_a_client_scope(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    create!(ClientScope {
        id: "s1",
        name: "profile",
        realm_id: acme.id.clone(),
        description: "Basic profile",
        protocol: "saml"
    })
    .await?;

    let response = app.get("/admin/realms/acme/client-scopes/s1").token(&token).await;
    response.assert_status(200);
    let scope = response.json();

    assert_eq!(scope["id"], "s1");
    assert_eq!(scope["name"], "profile");
    assert_eq!(scope["description"], "Basic profile");
    assert_eq!(scope["protocol"], "saml");
    assert_eq!(scope["attributes"], json!({}));

    Ok(())
}

#[laravel::test]
async fn a_scope_of_another_realm_is_not_reachable(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    scope_row(&acme, "s1", "profile").await?;
    scope_row(&other, "s9", "outsider").await?;

    for id in ["s9", "missing", "%00"] {
        for family in ["client-scopes", "client-templates"] {
            let response = app.get(format!("/admin/realms/acme/{family}/{id}")).token(&token).await;
            response.assert_status(404);
            assert_eq!(response.json()["errorMessage"], "Client scope not found.");
        }
    }

    let response = app.get("/admin/realms/missing/client-scopes").token(&token).await;
    response.assert_status(404);
    assert_eq!(response.json()["errorMessage"], "Realm not found.");

    Ok(())
}

#[laravel::test]
async fn the_legacy_alias_reads_the_same_scopes(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    scope_row(&acme, "s1", "profile").await?;

    let list = app.get("/admin/realms/acme/client-templates").token(&token).await;
    list.assert_status(200);
    assert_eq!(list.json()[0]["name"], "profile");

    let one = app.get("/admin/realms/acme/client-templates/s1").token(&token).await;
    one.assert_status(200);
    assert_eq!(one.json()["id"], "s1");

    Ok(())
}
