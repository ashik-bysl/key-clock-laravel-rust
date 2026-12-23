use app::actions::auth::seed::seed_admin;
use app::models::{Client, KeycloakRole, Realm};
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
        protocol: "openid-connect"
    })
    .await
}

async fn client_role_row(realm: &Realm, client: &str, id: &str, name: &str) -> laravel::Result<KeycloakRole> {
    create!(KeycloakRole {
        id: id,
        name: name,
        client_role: true,
        client: client,
        realm_id: realm.id.clone(),
        client_realm_constraint: client
    })
    .await
}

async fn realm_role_row(realm: &Realm, id: &str, name: &str) -> laravel::Result<KeycloakRole> {
    create!(KeycloakRole {
        id: id,
        name: name,
        realm_id: realm.id.clone(),
        realm: realm.id.clone(),
        client_realm_constraint: realm.id.clone()
    })
    .await
}

async fn role_attribute(role_id: &str, name: &str, value: &str) -> laravel::Result<()> {
    db::table("role_attribute")
        .insert(values! { id: uuid::Uuid::new_v4().to_string(), role_id: role_id, name: name, value: value })
        .await?;

    Ok(())
}

fn id_path(realm: &str, id: &str) -> String {
    format!("/admin/realms/{realm}/roles-by-id/{id}")
}

#[laravel::test]
async fn roles_by_id_requires_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.get(id_path("master", "x")).await.assert_status(401);
    app.put(id_path("master", "x")).json(json!({})).await.assert_status(401);
    app.delete(id_path("master", "x")).await.assert_status(401);

    Ok(())
}

#[laravel::test]
async fn an_admin_gets_updates_and_deletes_a_role_by_id(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1", "app").await?;
    realm_role_row(&acme, "r1", "viewer").await?;
    client_role_row(&acme, "c1", "r2", "manager").await?;
    role_attribute("r2", "team", "red").await?;

    let realm_role = app.get(id_path("acme", "r1")).token(&token).await;
    realm_role.assert_status(200);
    assert_eq!(realm_role.json()["name"], "viewer");
    assert_eq!(realm_role.json()["containerId"], "realm-acme");
    let client_role = app.get(id_path("acme", "r2")).token(&token).await.json();
    assert_eq!(client_role["name"], "manager");
    assert_eq!(client_role["clientRole"], true);
    assert_eq!(client_role["containerId"], "c1");
    assert_eq!(client_role["attributes"], json!({ "team": ["red"] }));

    app.put(id_path("acme", "r2"))
        .token(&token)
        .json(json!({ "name": "boss", "description": "Runs", "attributes": { "team": ["blue"] } }))
        .await
        .assert_status(204);
    let client_role = app.get(id_path("acme", "r2")).token(&token).await.json();
    assert_eq!(client_role["name"], "boss");
    assert_eq!(client_role["description"], "Runs");
    assert_eq!(client_role["attributes"], json!({ "team": ["blue"] }));
    app.put(id_path("acme", "r1"))
        .token(&token)
        .json(json!({ "name": "" }))
        .await
        .assert_status(400);
    app.put(id_path("acme", "r1"))
        .token(&token)
        .body("{nope")
        .await
        .assert_status(400);

    app.delete(id_path("acme", "r2")).token(&token).await.assert_status(204);
    app.get(id_path("acme", "r2")).token(&token).await.assert_status(404);
    app.delete(id_path("acme", "r1")).token(&token).await.assert_status(204);
    assert!(KeycloakRole::first_where(KeycloakRole::id.eq("r1")).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn a_role_of_another_realm_is_not_reachable(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    client_row(&other, "c3", "foreign").await?;
    realm_role_row(&other, "r1", "outsider").await?;
    client_role_row(&other, "c3", "r2", "foreign-role").await?;
    client_role_row(&acme, "no-such-client", "r3", "orphan").await?;

    for id in ["r1", "r2", "r3", "missing", "a%00b"] {
        let path = id_path("acme", id);
        let response = app.get(&path).token(&token).await;
        response.assert_status(404);
        assert_eq!(response.json()["errorMessage"], "Role not found.");
        app.put(&path)
            .token(&token)
            .json(json!({ "description": "x" }))
            .await
            .assert_status(404);
        app.delete(&path).token(&token).await.assert_status(404);
    }
    app.get(id_path("nope", "r1")).token(&token).await.assert_status(404);
    assert!(KeycloakRole::first_where(KeycloakRole::id.eq("r1")).await?.is_some());
    assert!(KeycloakRole::first_where(KeycloakRole::id.eq("r2")).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn protected_roles_cannot_be_deleted_or_renamed(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let master = KeycloakRole::first_where(KeycloakRole::name.eq("admin"))
        .await?
        .expect("the admin role");
    let acme = realm_row("acme").await?;
    realm_role_row(&acme, "default", "default-roles-acme").await?;
    db::table("realm")
        .filter(db::col("id").eq("realm-acme"))
        .update(values! { default_role: "default" })
        .await?;

    let path = id_path("master", &master.id);
    app.put(&path)
        .token(&token)
        .json(json!({ "name": "root" }))
        .await
        .assert_status(400);
    app.delete(&path).token(&token).await.assert_status(400);
    app.get(&path).token(&token).await.assert_status(200);
    app.delete(id_path("acme", "default"))
        .token(&token)
        .await
        .assert_status(400);
    app.get(id_path("acme", "default"))
        .token(&token)
        .await
        .assert_status(200);

    Ok(())
}
