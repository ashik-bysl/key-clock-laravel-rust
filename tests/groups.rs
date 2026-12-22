use app::actions::auth::seed::seed_admin;
use app::models::{KeycloakGroup, Realm};
use laravel::db::{self, values};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

const TOKEN_PATH: &str = "/realms/master/protocol/openid-connect/token";
const TOP: &str = " ";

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

async fn group_row(realm: &Realm, id: &str, name: &str, parent: &str) -> laravel::Result<KeycloakGroup> {
    create!(KeycloakGroup {
        id: id,
        name: name,
        parent_group: parent,
        realm_id: realm.id.clone()
    })
    .await
}

async fn group_attribute(group_id: &str, name: &str, value: &str) -> laravel::Result<()> {
    db::table("group_attribute")
        .insert(values! { id: uuid::Uuid::new_v4().to_string(), group_id: group_id, name: name, value: value })
        .await?;

    Ok(())
}

fn group_path(realm: &str, id: &str) -> String {
    format!("/admin/realms/{realm}/groups/{id}")
}

#[laravel::test]
async fn reading_a_group_requires_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.get("/admin/realms/master/groups/x").await.assert_status(401);

    Ok(())
}

#[laravel::test]
async fn an_admin_gets_a_group(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    group_row(&acme, "g1", "staff", TOP).await?;
    group_row(&acme, "g2", "ops", "g1").await?;
    group_row(&acme, "g3", "night", "g1").await?;
    group_attribute("g2", "region", "eu").await?;
    group_attribute("g2", "region", "us").await?;

    let top = app.get(group_path("acme", "g1")).token(&token).await;
    top.assert_status(200);
    let top = top.json();
    assert_eq!(top["id"], "g1");
    assert_eq!(top["name"], "staff");
    assert_eq!(top["path"], "/staff");
    assert_eq!(top["subGroupCount"], 2);
    assert!(top.get("parentId").is_none());
    assert_eq!(top["attributes"], json!({}));

    let child = app.get(group_path("acme", "g2")).token(&token).await.json();
    assert_eq!(child["path"], "/staff/ops");
    assert_eq!(child["parentId"], "g1");
    assert_eq!(child["subGroupCount"], 0);
    assert_eq!(child["attributes"]["region"].as_array().expect("two values").len(), 2);

    Ok(())
}

#[laravel::test]
async fn an_unknown_group_or_realm_is_a_404(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    group_row(&acme, "g1", "staff", TOP).await?;

    let response = app.get(group_path("acme", "nope")).token(&token).await;
    response.assert_status(404);
    assert_eq!(response.json()["errorMessage"], "Group not found.");

    let response = app.get(group_path("nope", "g1")).token(&token).await;
    response.assert_status(404);
    assert_eq!(response.json()["errorMessage"], "Realm not found.");

    app.get(group_path("acme", "a%00b"))
        .token(&token)
        .await
        .assert_status(404);

    Ok(())
}

#[laravel::test]
async fn a_group_of_another_realm_is_not_reachable(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;
    let other = realm_row("other").await?;
    group_row(&other, "g1", "staff", TOP).await?;

    app.get(group_path("acme", "g1")).token(&token).await.assert_status(404);
    app.get(group_path("other", "g1"))
        .token(&token)
        .await
        .assert_status(200);

    Ok(())
}

#[laravel::test]
async fn paths_escape_slashes(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    group_row(&acme, "g1", "a/b", TOP).await?;
    group_row(&acme, "g2", "c", "g1").await?;
    group_row(&acme, "g3", "d", "g2").await?;

    assert_eq!(
        app.get(group_path("acme", "g1")).token(&token).await.json()["path"],
        "/a~/b"
    );
    assert_eq!(
        app.get(group_path("acme", "g3")).token(&token).await.json()["path"],
        "/a~/b/c/d"
    );

    Ok(())
}
