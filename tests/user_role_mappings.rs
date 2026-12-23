use app::actions::auth::seed::seed_admin;
use app::models::{Client, KeycloakRole, Realm, UserEntity};
use laravel::db::{self, values};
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

async fn map_to_user(user: &str, role: &str) -> laravel::Result<()> {
    db::table("user_role_mapping")
        .insert(values! { role_id: role, user_id: user })
        .await?;

    Ok(())
}

fn names(roles: &serde_json::Value) -> Vec<String> {
    roles
        .as_array()
        .expect("a list")
        .iter()
        .map(|role| role["name"].as_str().expect("a name").to_string())
        .collect()
}

#[laravel::test]
async fn role_mapping_routes_require_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.get("/admin/realms/master/users/u1/role-mappings")
        .await
        .assert_status(401);
    app.get("/admin/realms/master/users/u1/role-mappings/realm")
        .await
        .assert_status(401);

    Ok(())
}

#[laravel::test]
async fn an_admin_lists_all_mappings_of_a_user(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    user_row(&acme, "u1", "jo").await?;
    user_row(&acme, "u2", "al").await?;
    client_row(&acme, "c1", "shop").await?;
    client_row(&acme, "c2", "blog").await?;
    role_row(&acme, "r1", "viewer").await?;
    role_row(&acme, "r2", "editor").await?;
    role_row(&acme, "r3", "unmapped").await?;
    client_role_row(&acme, "c1", "cr1", "sell").await?;
    client_role_row(&acme, "c1", "cr2", "audit").await?;
    client_role_row(&acme, "c2", "cr3", "post").await?;
    for role in ["r1", "r2", "cr1", "cr2"] {
        map_to_user("u1", role).await?;
    }
    map_to_user("u2", "r3").await?;
    map_to_user("u2", "cr3").await?;

    let response = app.get("/admin/realms/acme/users/u1/role-mappings").token(&token).await;
    response.assert_status(200);
    let body = response.json();

    assert_eq!(names(&body["realmMappings"]), ["editor", "viewer"]);
    assert_eq!(body["realmMappings"][1]["id"], "r1");
    assert_eq!(body["realmMappings"][1]["containerId"], "realm-acme");

    let clients = body["clientMappings"].as_object().expect("an object");
    assert_eq!(clients.len(), 1);
    assert_eq!(body["clientMappings"]["shop"]["id"], "c1");
    assert_eq!(body["clientMappings"]["shop"]["client"], "shop");
    assert_eq!(names(&body["clientMappings"]["shop"]["mappings"]), ["audit", "sell"]);
    assert_eq!(body["clientMappings"]["shop"]["mappings"][1]["clientRole"], true);

    let empty = app.get("/admin/realms/acme/users/u2/role-mappings").token(&token).await;
    empty.assert_status(200);
    assert!(empty.json().get("realmMappings").is_some());

    user_row(&acme, "u3", "bare").await?;
    let none = app.get("/admin/realms/acme/users/u3/role-mappings").token(&token).await;
    none.assert_status(200);
    assert_eq!(none.json(), serde_json::json!({}));

    Ok(())
}

#[laravel::test]
async fn an_admin_lists_the_realm_roles_of_a_user(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    user_row(&acme, "u1", "jo").await?;
    client_row(&acme, "c1", "shop").await?;
    role_row(&acme, "r1", "viewer").await?;
    role_row(&acme, "r2", "editor").await?;
    role_row(&acme, "r3", "unmapped").await?;
    client_role_row(&acme, "c1", "cr1", "sell").await?;
    for role in ["r1", "r2", "cr1"] {
        map_to_user("u1", role).await?;
    }

    let response = app
        .get("/admin/realms/acme/users/u1/role-mappings/realm")
        .token(&token)
        .await;
    response.assert_status(200);
    let roles = response.json();

    assert_eq!(names(&roles), ["editor", "viewer"]);
    assert_eq!(roles[0]["id"], "r2");
    assert_eq!(roles[0]["clientRole"], false);
    assert!(roles[0].get("attributes").is_none());

    user_row(&acme, "u2", "none").await?;
    let empty = app
        .get("/admin/realms/acme/users/u2/role-mappings/realm")
        .token(&token)
        .await;
    empty.assert_status(200);
    assert_eq!(empty.json(), serde_json::json!([]));

    Ok(())
}

#[laravel::test]
async fn unknown_owners_are_404(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    user_row(&acme, "u1", "jo").await?;
    user_row(&other, "u9", "outsider").await?;

    for path in [
        "/admin/realms/acme/users/u9/role-mappings",
        "/admin/realms/acme/users/u9/role-mappings/realm",
        "/admin/realms/acme/users/missing/role-mappings",
        "/admin/realms/acme/users/missing/role-mappings/realm",
        "/admin/realms/acme/users/%00/role-mappings",
        "/admin/realms/acme/users/%00/role-mappings/realm",
    ] {
        let response = app.get(path).token(&token).await;
        response.assert_status(404);
        assert_eq!(response.json()["errorMessage"], "User not found.", "{path}");
    }

    for path in [
        "/admin/realms/missing/users/u1/role-mappings",
        "/admin/realms/missing/users/u1/role-mappings/realm",
    ] {
        let response = app.get(path).token(&token).await;
        response.assert_status(404);
        assert_eq!(response.json()["errorMessage"], "Realm not found.", "{path}");
    }

    Ok(())
}
