use app::actions::auth::seed::seed_admin;
use app::models::{KeycloakRole, Realm};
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

async fn role_row(realm: &Realm, id: &str, name: &str) -> laravel::Result<KeycloakRole> {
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

async fn names(app: &Application, token: &str, path: &str) -> Vec<String> {
    let response = app.get(path).token(token).await;
    response.assert_status(200);

    response
        .json()
        .as_array()
        .expect("a list")
        .iter()
        .map(|role| role["name"].as_str().expect("a name").to_string())
        .collect()
}

#[laravel::test]
async fn reading_roles_requires_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.get("/admin/realms/master/roles").await.assert_status(401);
    app.get("/admin/realms/master/roles/admin").await.assert_status(401);

    Ok(())
}

#[laravel::test]
async fn an_admin_lists_realm_roles(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    role_row(&acme, "r1", "viewer").await?;
    role_row(&acme, "r2", "editor").await?;
    role_row(&other, "r3", "outsider").await?;
    create!(KeycloakRole {
        id: "r4",
        name: "client-role",
        client_role: true,
        client: "c1",
        realm_id: acme.id.clone(),
        client_realm_constraint: "c1"
    })
    .await?;
    role_attribute("r1", "team", "red").await?;
    role_attribute("r1", "team", "blue").await?;
    db::table("composite_role")
        .insert(values! { composite: "r1", child_role: "r2" })
        .await?;

    let response = app.get("/admin/realms/acme/roles").token(&token).await;
    response.assert_status(200);
    let roles = response.json();
    let roles = roles.as_array().expect("a list");
    assert_eq!(roles.len(), 2);
    assert_eq!(roles[0]["name"], "editor");
    assert_eq!(roles[1]["name"], "viewer");
    assert_eq!(roles[1]["id"], "r1");
    assert_eq!(roles[1]["composite"], true);
    assert_eq!(roles[0]["composite"], false);
    assert_eq!(roles[1]["clientRole"], false);
    assert_eq!(roles[1]["containerId"], "realm-acme");
    assert!(roles[1].get("attributes").is_none());

    let full = app
        .get("/admin/realms/acme/roles?briefRepresentation=false")
        .token(&token)
        .await
        .json();
    let mut team: Vec<String> = full[1]["attributes"]["team"]
        .as_array()
        .expect("values")
        .iter()
        .map(|value| value.as_str().expect("text").to_string())
        .collect();
    team.sort();
    assert_eq!(team, ["blue", "red"]);
    assert_eq!(full[0]["attributes"], json!({}));

    assert_eq!(
        names(&app, &token, "/admin/realms/acme/roles?search=EDIT").await,
        ["editor"]
    );
    assert!(
        names(&app, &token, "/admin/realms/acme/roles?search=zzz")
            .await
            .is_empty()
    );

    Ok(())
}

#[laravel::test]
async fn an_admin_gets_a_realm_role(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    role_row(&acme, "r1", "viewer").await?;
    db::table("keycloak_role")
        .filter(db::col("id").eq("r1"))
        .update(values! { description: "Can look" })
        .await?;
    role_attribute("r1", "team", "red").await?;

    let response = app.get("/admin/realms/acme/roles/viewer").token(&token).await;
    response.assert_status(200);
    let role = response.json();
    assert_eq!(role["id"], "r1");
    assert_eq!(role["name"], "viewer");
    assert_eq!(role["description"], "Can look");
    assert_eq!(role["composite"], false);
    assert_eq!(role["clientRole"], false);
    assert_eq!(role["containerId"], "realm-acme");
    assert_eq!(role["attributes"], json!({ "team": ["red"] }));

    Ok(())
}

#[laravel::test]
async fn unknown_roles_and_realms_are_404(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    role_row(&other, "r1", "outsider").await?;
    create!(KeycloakRole {
        id: "r2",
        name: "client-role",
        client_role: true,
        client: "c1",
        realm_id: acme.id.clone(),
        client_realm_constraint: "c1"
    })
    .await?;

    for path in [
        "/admin/realms/acme/roles/missing",
        "/admin/realms/acme/roles/outsider",
        "/admin/realms/acme/roles/client-role",
        "/admin/realms/acme/roles/a%00b",
    ] {
        let response = app.get(path).token(&token).await;
        response.assert_status(404);
        assert_eq!(response.json()["errorMessage"], "Role not found.");
    }
    for path in ["/admin/realms/nope/roles", "/admin/realms/nope/roles/x"] {
        let response = app.get(path).token(&token).await;
        response.assert_status(404);
        assert_eq!(response.json()["errorMessage"], "Realm not found.");
    }

    Ok(())
}

#[laravel::test]
async fn names_with_spaces_and_unicode_resolve(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    role_row(&acme, "r1", "super user").await?;
    role_row(&acme, "r2", "gérant").await?;

    app.get("/admin/realms/acme/roles/super%20user")
        .token(&token)
        .await
        .assert_status(200);
    let response = app.get("/admin/realms/acme/roles/g%C3%A9rant").token(&token).await;
    response.assert_status(200);
    assert_eq!(response.json()["id"], "r2");

    Ok(())
}

#[laravel::test]
async fn filters_treat_wildcards_as_text(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    role_row(&acme, "r1", "a_b").await?;
    role_row(&acme, "r2", "axb").await?;
    role_row(&acme, "r3", "100%").await?;
    role_row(&acme, "r4", "back\\slash").await?;

    assert_eq!(
        names(&app, &token, "/admin/realms/acme/roles?search=a_b").await,
        ["a_b"]
    );
    assert_eq!(
        names(&app, &token, "/admin/realms/acme/roles?search=%25").await,
        ["100%"]
    );
    assert_eq!(
        names(&app, &token, "/admin/realms/acme/roles?search=%5C").await,
        ["back\\slash"]
    );
    assert_eq!(
        names(&app, &token, "/admin/realms/acme/roles?search=%27").await.len(),
        0
    );
    app.get("/admin/realms/acme/roles?search=a%00b")
        .token(&token)
        .await
        .assert_status(400);

    Ok(())
}

#[laravel::test]
async fn paging_values_are_bounded(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    for index in 0..1005 {
        role_row(&acme, &format!("id-{index}"), &format!("r{index:04}")).await?;
    }
    let count = |query: &str| {
        let path = format!("/admin/realms/acme/roles?{query}");
        let app = &app;
        let token = &token;
        async move { names(app, token, &path).await.len() }
    };

    assert_eq!(count("first=1&max=2").await, 2);
    assert_eq!(count("").await, 100);
    assert_eq!(count("max=999999").await, 1000);
    assert_eq!(count("max=0").await, 100);
    assert_eq!(count("max=-5").await, 100);
    assert_eq!(count("max=abc").await, 100);
    assert_eq!(count("first=-1&max=3").await, 3);
    assert_eq!(count("first=1003&max=10").await, 2);
    assert_eq!(count("first=999999").await, 0);

    Ok(())
}
