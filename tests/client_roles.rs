use app::actions::auth::seed::seed_admin;
use app::models::{Client, KeycloakRole, Realm, UserEntity};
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

fn roles_path(realm: &str, client: &str) -> String {
    format!("/admin/realms/{realm}/clients/{client}/roles")
}

fn role_path(realm: &str, client: &str, name: &str) -> String {
    format!("{}/{name}", roles_path(realm, client))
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

async fn snapshot() -> laravel::Result<Vec<(String, u64)>> {
    let tables = db::query!("SELECT tablename FROM pg_tables WHERE schemaname = 'public' ORDER BY 1")
        .select_as::<String>()
        .await?;
    let mut counts = Vec::new();

    for table in tables {
        counts.push((table.clone(), db::table(table.as_str()).count().await?));
    }

    Ok(counts)
}

#[laravel::test]
async fn client_role_routes_require_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.get(roles_path("master", "c1")).await.assert_status(401);
    app.post(roles_path("master", "c1"))
        .json(json!({ "name": "x" }))
        .await
        .assert_status(401);
    app.get(role_path("master", "c1", "x")).await.assert_status(401);
    app.put(role_path("master", "c1", "x"))
        .json(json!({}))
        .await
        .assert_status(401);
    app.delete(role_path("master", "c1", "x")).await.assert_status(401);

    Ok(())
}

#[laravel::test]
async fn an_admin_creates_lists_and_gets_client_roles(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1", "app").await?;
    client_row(&acme, "c2", "other-app").await?;
    realm_role_row(&acme, "r0", "realm-role").await?;
    client_role_row(&acme, "c2", "r9", "theirs").await?;

    let response = app
        .post(roles_path("acme", "c1"))
        .token(&token)
        .json(json!({ "name": "manager", "description": "Manages", "attributes": { "team": ["red"] } }))
        .await;
    response.assert_status(201);
    let location = response.header("Location").expect("a location");
    assert!(
        location.ends_with("/admin/realms/acme/clients/c1/roles/manager"),
        "{location}"
    );
    app.post(roles_path("acme", "c1"))
        .token(&token)
        .json(json!({ "name": "auditor" }))
        .await
        .assert_status(201);

    let row = KeycloakRole::first_where(KeycloakRole::name.eq("manager"))
        .await?
        .expect("a row");
    assert!(row.client_role);
    assert_eq!(row.client.as_deref(), Some("c1"));
    assert_eq!(row.client_realm_constraint.as_deref(), Some("c1"));
    assert_eq!(row.realm_id.as_deref(), Some("realm-acme"));
    assert_eq!(row.realm, None);

    assert_eq!(
        names(&app, &token, &roles_path("acme", "c1")).await,
        ["auditor", "manager"]
    );
    assert_eq!(
        names(&app, &token, &format!("{}?search=MAN", roles_path("acme", "c1"))).await,
        ["manager"]
    );
    assert_eq!(
        names(&app, &token, &format!("{}?first=1&max=1", roles_path("acme", "c1"))).await,
        ["manager"]
    );
    let full = app
        .get(format!("{}?briefRepresentation=false", roles_path("acme", "c1")))
        .token(&token)
        .await
        .json();
    assert_eq!(full[1]["attributes"], json!({ "team": ["red"] }));
    assert_eq!(full[0]["attributes"], json!({}));

    let role = app.get(role_path("acme", "c1", "manager")).token(&token).await.json();
    assert_eq!(role["name"], "manager");
    assert_eq!(role["description"], "Manages");
    assert_eq!(role["clientRole"], true);
    assert_eq!(role["containerId"], "c1");
    assert_eq!(role["composite"], false);
    assert_eq!(role["attributes"], json!({ "team": ["red"] }));

    Ok(())
}

#[laravel::test]
async fn a_role_of_another_realm_or_client_is_not_reachable(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    client_row(&acme, "c1", "app").await?;
    client_row(&acme, "c2", "second").await?;
    client_row(&other, "c3", "foreign").await?;
    client_role_row(&acme, "c2", "r1", "theirs").await?;
    client_role_row(&other, "c3", "r2", "foreign-role").await?;
    realm_role_row(&acme, "r3", "realm-role").await?;
    let before = snapshot().await?;

    for (client, name) in [
        ("c1", "theirs"),
        ("c1", "realm-role"),
        ("c3", "foreign-role"),
        ("c1", "missing"),
        ("c1", "a%00b"),
    ] {
        let path = role_path("acme", client, name);
        let response = app.get(&path).token(&token).await;
        response.assert_status(404);
        app.put(&path)
            .token(&token)
            .json(json!({ "description": "x" }))
            .await
            .assert_status(404);
        app.delete(&path).token(&token).await.assert_status(404);
    }
    for path in [
        roles_path("acme", "c3"),
        roles_path("acme", "missing"),
        roles_path("acme", "a%00b"),
    ] {
        let response = app.get(&path).token(&token).await;
        response.assert_status(404);
        assert_eq!(response.json()["errorMessage"], "Client not found.");
        app.post(&path)
            .token(&token)
            .json(json!({ "name": "x" }))
            .await
            .assert_status(404);
    }
    app.get(roles_path("nope", "c1")).token(&token).await.assert_status(404);

    assert_eq!(snapshot().await?, before);

    Ok(())
}

#[laravel::test]
async fn names_are_unique_per_container(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1", "app").await?;
    client_row(&acme, "c2", "second").await?;
    realm_role_row(&acme, "r0", "shared").await?;
    let create = |client: &str, name: &str| {
        app.post(roles_path("acme", client))
            .token(&token)
            .json(json!({ "name": name }))
    };

    create("c1", "shared").await.assert_status(201);
    create("c2", "shared").await.assert_status(201);
    create("c1", "shared").await.assert_status(409);
    create("c1", "Shared").await.assert_status(201);
    create("c1", "other").await.assert_status(201);

    app.put(role_path("acme", "c1", "other"))
        .token(&token)
        .json(json!({ "name": "shared" }))
        .await
        .assert_status(409);
    app.put(role_path("acme", "c1", "other"))
        .token(&token)
        .json(json!({ "name": "fresh" }))
        .await
        .assert_status(204);
    app.get(role_path("acme", "c1", "fresh"))
        .token(&token)
        .await
        .assert_status(200);

    app.post(roles_path("acme", "c1"))
        .token(&token)
        .json(json!({ "name": "" }))
        .await
        .assert_status(400);

    Ok(())
}

#[laravel::test]
async fn an_admin_updates_and_deletes_a_client_role(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1", "app").await?;
    client_role_row(&acme, "c1", "r1", "manager").await?;
    role_attribute("r1", "old", "1").await?;
    create!(UserEntity {
        id: "user",
        username: "jo",
        realm_id: acme.id.clone(),
        enabled: true,
        email_constraint: uuid::Uuid::new_v4().to_string()
    })
    .await?;
    db::table("user_role_mapping")
        .insert(values! { role_id: "r1", user_id: "user" })
        .await?;
    let before = snapshot().await?;

    app.put(role_path("acme", "c1", "manager"))
        .token(&token)
        .json(json!({ "description": "New", "attributes": { "team": ["blue"] } }))
        .await
        .assert_status(204);
    let role = app.get(role_path("acme", "c1", "manager")).token(&token).await.json();
    assert_eq!(role["description"], "New");
    assert_eq!(role["attributes"], json!({ "team": ["blue"] }));

    app.delete(role_path("acme", "c1", "manager"))
        .token(&token)
        .await
        .assert_status(204);
    app.get(role_path("acme", "c1", "manager"))
        .token(&token)
        .await
        .assert_status(404);

    let after = snapshot().await?;
    let changed: Vec<_> = before
        .iter()
        .zip(&after)
        .filter(|(a, b)| a != b)
        .map(|(a, _)| a.0.as_str())
        .collect();
    assert_eq!(changed, ["keycloak_role", "role_attribute", "user_role_mapping"]);

    Ok(())
}

#[laravel::test]
async fn deleting_a_client_removes_its_roles_and_their_mappings(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1", "app").await?;
    realm_role_row(&acme, "r0", "member").await?;
    client_role_row(&acme, "c1", "r1", "manager").await?;
    role_attribute("r1", "k", "v").await?;
    create!(UserEntity {
        id: "user",
        username: "jo",
        realm_id: acme.id.clone(),
        enabled: true,
        email_constraint: uuid::Uuid::new_v4().to_string()
    })
    .await?;
    db::table("user_role_mapping")
        .insert(values! { role_id: "r1", user_id: "user" })
        .await?;
    db::table("composite_role")
        .insert(values! { composite: "r0", child_role: "r1" })
        .await?;
    db::table("composite_role")
        .insert(values! { composite: "r1", child_role: "r0" })
        .await?;

    app.delete("/admin/realms/acme/clients/c1")
        .token(&token)
        .await
        .assert_status(204);

    assert_eq!(db::table("composite_role").count().await?, 0);
    assert_eq!(db::table("role_attribute").count().await?, 0);
    assert_eq!(
        db::table("user_role_mapping")
            .filter(db::col("role_id").eq("r1"))
            .count()
            .await?,
        0
    );
    assert!(KeycloakRole::first_where(KeycloakRole::id.eq("r1")).await?.is_none());
    assert!(KeycloakRole::first_where(KeycloakRole::id.eq("r0")).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn client_role_composites_work(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    client_row(&acme, "c1", "app").await?;
    client_row(&acme, "c2", "second").await?;
    client_row(&other, "c9", "foreign").await?;
    client_role_row(&acme, "c1", "r1", "manager").await?;
    client_role_row(&acme, "c1", "r2", "auditor").await?;
    client_role_row(&acme, "c2", "r3", "reader").await?;
    client_role_row(&other, "c9", "r4", "foreign-role").await?;
    realm_role_row(&acme, "r5", "member").await?;
    let path = format!("{}/composites", role_path("acme", "c1", "manager"));

    app.post(&path)
        .token(&token)
        .json(json!([{ "id": "r2" }, { "id": "r3" }, { "id": "r5" }]))
        .await
        .assert_status(204);
    assert_eq!(names(&app, &token, &path).await, ["auditor", "member", "reader"]);
    assert_eq!(names(&app, &token, &format!("{path}/realm")).await, ["member"]);
    assert_eq!(names(&app, &token, &format!("{path}/clients/c1")).await, ["auditor"]);
    assert_eq!(names(&app, &token, &format!("{path}/clients/c2")).await, ["reader"]);
    app.get(format!("{path}/clients/c9"))
        .token(&token)
        .await
        .assert_status(404);
    assert_eq!(
        app.get(role_path("acme", "c1", "manager")).token(&token).await.json()["composite"],
        true
    );

    app.post(&path)
        .token(&token)
        .json(json!([{ "id": "r4" }]))
        .await
        .assert_status(404);
    app.post(&path)
        .token(&token)
        .json(json!([{ "id": "r1" }]))
        .await
        .assert_status(400);
    app.delete(&path)
        .token(&token)
        .json(json!([{ "id": "r3" }]))
        .await
        .assert_status(204);
    assert_eq!(names(&app, &token, &path).await, ["auditor", "member"]);

    app.get(format!("{}/composites", role_path("acme", "c2", "manager")))
        .token(&token)
        .await
        .assert_status(404);
    app.get(format!("{}/composites", role_path("acme", "c9", "manager")))
        .token(&token)
        .await
        .assert_status(404);
    app.get(format!("{}/composites", role_path("acme", "c1", "reader")))
        .token(&token)
        .await
        .assert_status(404);

    Ok(())
}

#[laravel::test]
async fn client_role_holders_work(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1", "app").await?;
    client_row(&acme, "c2", "second").await?;
    client_role_row(&acme, "c1", "r1", "manager").await?;
    client_role_row(&acme, "c2", "r2", "manager").await?;
    create!(UserEntity {
        id: "u1",
        username: "amy",
        realm_id: acme.id.clone(),
        enabled: true,
        email_constraint: uuid::Uuid::new_v4().to_string()
    })
    .await?;
    create!(app::models::KeycloakGroup {
        id: "g1",
        name: "staff",
        parent_group: " ",
        realm_id: acme.id.clone()
    })
    .await?;
    db::table("user_role_mapping")
        .insert(values! { role_id: "r1", user_id: "u1" })
        .await?;
    db::table("group_role_mapping")
        .insert(values! { role_id: "r1", group_id: "g1" })
        .await?;

    let users = app
        .get(format!("{}/users", role_path("acme", "c1", "manager")))
        .token(&token)
        .await;
    users.assert_status(200);
    assert_eq!(users.json()[0]["username"], "amy");
    let groups = app
        .get(format!("{}/groups", role_path("acme", "c1", "manager")))
        .token(&token)
        .await;
    groups.assert_status(200);
    assert_eq!(groups.json()[0]["name"], "staff");

    for tail in ["users", "groups"] {
        let other = app
            .get(format!("{}/{tail}", role_path("acme", "c2", "manager")))
            .token(&token)
            .await;
        other.assert_status(200);
        assert_eq!(other.json(), json!([]));
        app.get(format!("{}/{tail}", role_path("acme", "c1", "missing")))
            .token(&token)
            .await
            .assert_status(404);
        app.get(format!("{}/{tail}", role_path("acme", "nope", "manager")))
            .token(&token)
            .await
            .assert_status(404);
        app.get(format!("{}/{tail}", role_path("acme", "c1", "manager")))
            .await
            .assert_status(401);
    }

    Ok(())
}
