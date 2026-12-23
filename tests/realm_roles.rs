use app::actions::auth::seed::seed_admin;
use app::models::{Client, ClientSession, KeycloakGroup, KeycloakRole, Realm, UserEntity, UserSession};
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

fn role_path(realm: &str, name: &str) -> String {
    format!("/admin/realms/{realm}/roles/{name}")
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

async fn shared_rows(realm: &Realm) -> laravel::Result<()> {
    role_row(realm, "leader", "leader").await?;
    role_row(realm, "member", "member").await?;
    create!(UserEntity {
        id: "user",
        username: "jo",
        realm_id: realm.id.clone(),
        enabled: true,
        email_constraint: uuid::Uuid::new_v4().to_string()
    })
    .await?;
    create!(KeycloakGroup {
        id: "group",
        name: "staff",
        parent_group: " ",
        realm_id: realm.id.clone()
    })
    .await?;
    create!(Client {
        id: "client",
        client_id: "app",
        realm_id: realm.id.clone(),
        enabled: true,
        protocol: "openid-connect"
    })
    .await?;
    create!(UserSession {
        id: "session",
        realm_id: realm.id.clone(),
        user_id: "user"
    })
    .await?;
    create!(ClientSession {
        id: "client-session",
        client_id: "client",
        session_id: "session",
        realm_id: realm.id.clone()
    })
    .await?;
    db::table("client_scope")
        .insert(values! { id: "scope", name: "profile", realm_id: realm.id.clone() })
        .await?;

    Ok(())
}

/// A role with an attribute, a parent and a child, and every kind of mapping the shared rows can hold.
async fn filled_role(realm: &Realm, name: &str) -> laravel::Result<()> {
    let id = format!("id-{name}");
    role_row(realm, &id, name).await?;
    role_attribute(&id, "k", "v").await?;
    db::table("composite_role")
        .insert(values! { composite: "leader", child_role: id.clone() })
        .await?;
    db::table("composite_role")
        .insert(values! { composite: id.clone(), child_role: "member" })
        .await?;
    db::table("user_role_mapping")
        .insert(values! { role_id: id.clone(), user_id: "user" })
        .await?;
    db::table("group_role_mapping")
        .insert(values! { role_id: id.clone(), group_id: "group" })
        .await?;
    db::table("fed_user_role_mapping")
        .insert(values! { role_id: id.clone(), user_id: "user", realm_id: realm.id.clone() })
        .await?;
    db::table("scope_mapping")
        .insert(values! { client_id: "client", role_id: id.clone() })
        .await?;
    db::table("client_scope_role_mapping")
        .insert(values! { scope_id: "scope", role_id: id.clone() })
        .await?;
    db::table("client_session_role")
        .insert(values! { client_session: "client-session", role_id: id })
        .await?;

    Ok(())
}

#[laravel::test]
async fn changing_roles_requires_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.post("/admin/realms/master/roles")
        .json(json!({ "name": "x" }))
        .await
        .assert_status(401);
    app.put("/admin/realms/master/roles/admin")
        .json(json!({}))
        .await
        .assert_status(401);
    app.delete("/admin/realms/master/roles/admin").await.assert_status(401);

    Ok(())
}

#[laravel::test]
async fn an_admin_creates_a_realm_role(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;

    let response = app
        .post("/admin/realms/acme/roles")
        .token(&token)
        .json(json!({
            "id": "chosen",
            "name": "  editor ",
            "description": "Can edit",
            "composite": true,
            "clientRole": true,
            "containerId": "elsewhere",
            "attributes": { "team": ["red", "blue"], "level": 3 }
        }))
        .await;
    response.assert_status(201);
    let location = response.header("Location").expect("a location");
    assert!(location.ends_with("/admin/realms/acme/roles/editor"), "{location}");
    assert!(response.text().is_empty());

    let role = app.get(role_path("acme", "editor")).token(&token).await.json();
    assert_ne!(role["id"], "chosen");
    assert_eq!(role["name"], "editor");
    assert_eq!(role["description"], "Can edit");
    assert_eq!(role["composite"], false);
    assert_eq!(role["clientRole"], false);
    assert_eq!(role["containerId"], "realm-acme");
    assert_eq!(role["attributes"]["level"], json!(["3"]));
    assert_eq!(role["attributes"]["team"].as_array().expect("values").len(), 2);

    let row = KeycloakRole::first_where(KeycloakRole::name.eq("editor"))
        .await?
        .expect("a row");
    assert_eq!(row.realm_id.as_deref(), Some("realm-acme"));
    assert_eq!(row.realm.as_deref(), Some("realm-acme"));
    assert_eq!(row.client_realm_constraint.as_deref(), Some("realm-acme"));
    assert!(!row.client_role);

    app.post("/admin/realms/nope/roles")
        .token(&token)
        .json(json!({ "name": "x" }))
        .await
        .assert_status(404);

    Ok(())
}

#[laravel::test]
async fn names_are_unique_per_container(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    realm_row("other").await?;
    let create = |realm: &str, name: &str| {
        app.post(format!("/admin/realms/{realm}/roles"))
            .token(&token)
            .json(json!({ "name": name }))
    };

    create("acme", "dup").await.assert_status(201);
    let response = create("acme", "dup").await;
    response.assert_status(409);
    assert!(response.json()["errorMessage"].is_string());
    create("acme", "Dup").await.assert_status(201);
    create("other", "dup").await.assert_status(201);

    create!(KeycloakRole {
        id: "seeded",
        name: "seeded",
        realm_id: acme.id.clone(),
        realm: acme.id.clone()
    })
    .await?;
    create("acme", "seeded").await.assert_status(409);

    create!(KeycloakRole {
        id: "client-role",
        name: "clash",
        client_role: true,
        client: "c1",
        realm_id: acme.id.clone(),
        client_realm_constraint: "c1"
    })
    .await?;
    create("acme", "clash").await.assert_status(201);

    assert_eq!(
        KeycloakRole::query()
            .filter(KeycloakRole::name.eq("dup"))
            .count()
            .await?,
        2
    );

    Ok(())
}

#[laravel::test]
async fn invalid_bodies_are_rejected(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;
    let before = snapshot().await?;
    let long = "x".repeat(256);

    let bodies = [
        json!([]),
        json!("text"),
        json!({}),
        json!({ "name": null }),
        json!({ "name": "" }),
        json!({ "name": "   " }),
        json!({ "name": 5 }),
        json!({ "name": long }),
        json!({ "name": "a\nb" }),
        json!({ "name": "a\u{0}b" }),
        json!({ "name": "ok", "description": 5 }),
        json!({ "name": "ok", "description": long }),
        json!({ "name": "ok", "attributes": [] }),
        json!({ "name": "ok", "attributes": { "k": long } }),
        json!({ "name": "ok", "attributes": { "k": { "deep": 1 } } }),
        json!({ "name": "ok", "attributes": { "": "v" } }),
    ];

    for body in bodies {
        app.post("/admin/realms/acme/roles")
            .token(&token)
            .json(body)
            .await
            .assert_status(400);
    }
    app.post("/admin/realms/acme/roles")
        .token(&token)
        .body("{not json")
        .await
        .assert_status(400);

    assert_eq!(snapshot().await?, before);

    Ok(())
}

#[laravel::test]
async fn an_admin_updates_a_realm_role(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    role_row(&acme, "r1", "viewer").await?;
    role_row(&acme, "r2", "editor").await?;
    role_row(&other, "r3", "outsider").await?;
    role_attribute("r1", "old", "1").await?;
    let put = |name: &str, body: serde_json::Value| app.put(role_path("acme", name)).token(&token).json(body);
    let get = |name: &str| app.get(role_path("acme", name)).token(&token);

    put(
        "viewer",
        json!({ "description": "Looks", "attributes": { "team": ["red"] }, "id": "x", "composite": true }),
    )
    .await
    .assert_status(204);
    let role = get("viewer").await.json();
    assert_eq!(role["id"], "r1");
    assert_eq!(role["description"], "Looks");
    assert_eq!(role["attributes"], json!({ "team": ["red"] }));
    assert_eq!(role["composite"], false);

    put("viewer", json!({})).await.assert_status(204);
    let role = get("viewer").await.json();
    assert_eq!(role["description"], "Looks");
    assert_eq!(role["attributes"], json!({ "team": ["red"] }));

    put("viewer", json!({ "attributes": {} })).await.assert_status(204);
    assert_eq!(get("viewer").await.json()["attributes"], json!({}));

    put("viewer", json!({ "description": "" })).await.assert_status(204);
    assert!(get("viewer").await.json().get("description").is_none());

    put("viewer", json!({ "name": "viewer" })).await.assert_status(204);
    put("viewer", json!({ "name": "editor" })).await.assert_status(409);
    put("viewer", json!({ "name": " reader " })).await.assert_status(204);
    get("viewer").await.assert_status(404);
    assert_eq!(get("reader").await.json()["id"], "r1");

    put("reader", json!({ "name": "" })).await.assert_status(400);
    put("reader", json!({ "description": 5 })).await.assert_status(400);
    app.put(role_path("acme", "reader"))
        .token(&token)
        .body("{nope")
        .await
        .assert_status(400);
    put("missing", json!({})).await.assert_status(404);
    put("outsider", json!({})).await.assert_status(404);
    app.put(role_path("nope", "reader"))
        .token(&token)
        .json(json!({}))
        .await
        .assert_status(404);

    Ok(())
}

#[laravel::test]
async fn protected_roles_cannot_be_deleted_or_renamed(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    role_row(&acme, "default", "default-roles-acme").await?;
    db::table("realm")
        .filter(db::col("id").eq("realm-acme"))
        .update(values! { default_role: "default" })
        .await?;

    app.put(role_path("master", "admin"))
        .token(&token)
        .json(json!({ "name": "root" }))
        .await
        .assert_status(400);
    app.delete(role_path("master", "admin"))
        .token(&token)
        .await
        .assert_status(400);
    app.put(role_path("master", "admin"))
        .token(&token)
        .json(json!({ "description": "still fine" }))
        .await
        .assert_status(204);
    app.get(role_path("master", "admin"))
        .token(&token)
        .await
        .assert_status(200);

    app.delete(role_path("acme", "default-roles-acme"))
        .token(&token)
        .await
        .assert_status(400);
    app.get(role_path("acme", "default-roles-acme"))
        .token(&token)
        .await
        .assert_status(200);

    Ok(())
}

#[laravel::test]
async fn deleting_a_role_removes_its_rows(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    shared_rows(&acme).await?;
    filled_role(&acme, "keeper").await?;
    let before = snapshot().await?;
    filled_role(&acme, "goner").await?;
    assert_ne!(snapshot().await?, before);

    app.delete(role_path("acme", "goner"))
        .token(&token)
        .await
        .assert_status(204);

    assert_eq!(snapshot().await?, before);
    app.get(role_path("acme", "goner"))
        .token(&token)
        .await
        .assert_status(404);
    app.get(role_path("acme", "keeper"))
        .token(&token)
        .await
        .assert_status(200);
    app.get(role_path("acme", "member"))
        .token(&token)
        .await
        .assert_status(200);
    app.delete(role_path("acme", "goner"))
        .token(&token)
        .await
        .assert_status(404);
    app.delete(role_path("acme", "a%00b"))
        .token(&token)
        .await
        .assert_status(404);
    app.delete(role_path("nope", "keeper"))
        .token(&token)
        .await
        .assert_status(404);

    Ok(())
}

#[laravel::test]
async fn deleting_a_realm_still_works_with_roles(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let before = snapshot().await?;
    let acme = realm_row("acme").await?;
    shared_rows(&acme).await?;
    filled_role(&acme, "one").await?;

    app.delete("/admin/realms/acme").token(&token).await.assert_status(204);

    assert_eq!(snapshot().await?, before);

    Ok(())
}

fn composites_path(realm: &str, name: &str) -> String {
    format!("/admin/realms/{realm}/roles/{name}/composites")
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

async fn child_count(parent: &str) -> laravel::Result<u64> {
    db::table("composite_role")
        .filter(db::col("composite").eq(parent))
        .count()
        .await
}

#[laravel::test]
async fn composite_routes_require_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;
    let path = composites_path("master", "admin");

    app.get(&path).await.assert_status(401);
    app.post(&path).json(json!([])).await.assert_status(401);
    app.delete(&path).json(json!([])).await.assert_status(401);
    app.get(format!("{path}/realm")).await.assert_status(401);
    app.get(format!("{path}/clients/c1")).await.assert_status(401);

    Ok(())
}

#[laravel::test]
async fn an_admin_adds_lists_and_removes_composites(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    client_row(&acme, "c1", "app").await?;
    client_row(&other, "c9", "foreign").await?;
    role_row(&acme, "r1", "parent").await?;
    role_row(&acme, "r2", "editor").await?;
    role_row(&acme, "r4", "viewer").await?;
    client_role_row(&acme, "c1", "r3", "manager").await?;
    let path = composites_path("acme", "parent");

    app.get(&path)
        .token(&token)
        .await
        .assert_status(200)
        .assert_json(json!([]));

    app.post(&path)
        .token(&token)
        .json(json!([{ "id": "r2", "name": "ignored" }, { "id": "r3" }]))
        .await
        .assert_status(204);
    app.post(&path)
        .token(&token)
        .json(json!([{ "id": "r2" }, { "id": "r2" }]))
        .await
        .assert_status(204);
    assert_eq!(child_count("r1").await?, 2);
    app.post(&path).token(&token).json(json!([])).await.assert_status(204);

    let listed = app.get(&path).token(&token).await.json();
    let listed = listed.as_array().expect("a list");
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[0]["name"], "editor");
    assert_eq!(listed[1]["name"], "manager");
    assert_eq!(listed[1]["clientRole"], true);
    assert_eq!(listed[1]["containerId"], "c1");
    assert!(listed[0].get("attributes").is_none());
    assert_eq!(
        app.get(role_path("acme", "parent")).token(&token).await.json()["composite"],
        true
    );

    assert_eq!(names(&app, &token, &format!("{path}/realm")).await, ["editor"]);
    assert_eq!(names(&app, &token, &format!("{path}/clients/c1")).await, ["manager"]);
    for client in ["c9", "missing", "a%00b"] {
        let response = app.get(format!("{path}/clients/{client}")).token(&token).await;
        response.assert_status(404);
        assert_eq!(response.json()["errorMessage"], "Client not found.");
    }

    app.delete(&path)
        .token(&token)
        .json(json!([{ "id": "r2" }, { "id": "r4" }]))
        .await
        .assert_status(204);
    assert_eq!(names(&app, &token, &path).await, ["manager"]);
    app.delete(&path)
        .token(&token)
        .json(json!([{ "id": "r3" }]))
        .await
        .assert_status(204);
    assert!(names(&app, &token, &path).await.is_empty());
    assert_eq!(
        app.get(role_path("acme", "parent")).token(&token).await.json()["composite"],
        false
    );

    Ok(())
}

#[laravel::test]
async fn composites_cannot_form_a_cycle(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    for index in 0..300 {
        role_row(&acme, &format!("x{index}"), &format!("x{index}")).await?;
    }
    for name in ["a", "b", "c", "d"] {
        role_row(&acme, name, name).await?;
    }
    let add = |parent: &str, child: &str| {
        app.post(composites_path("acme", parent))
            .token(&token)
            .json(json!([{ "id": child }]))
    };

    add("a", "a").await.assert_status(400);
    add("a", "b").await.assert_status(204);
    let response = add("b", "a").await;
    response.assert_status(400);
    assert!(response.json()["errorMessage"].is_string());

    for index in 0..299 {
        add(&format!("x{index}"), &format!("x{}", index + 1))
            .await
            .assert_status(204);
    }
    add("x299", "x0").await.assert_status(400);
    add("x150", "x10").await.assert_status(400);
    add("x0", "x299").await.assert_status(204);

    add("a", "c").await.assert_status(204);
    add("b", "d").await.assert_status(204);
    add("c", "d").await.assert_status(204);
    add("d", "a").await.assert_status(400);
    add("d", "c").await.assert_status(400);

    assert_eq!(child_count("a").await?, 2);
    assert_eq!(child_count("x299").await?, 0);
    assert_eq!(child_count("d").await?, 0);

    Ok(())
}

#[laravel::test]
async fn composites_with_unknown_or_foreign_roles_are_404(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    client_row(&other, "c9", "foreign").await?;
    role_row(&acme, "r1", "parent").await?;
    role_row(&acme, "r2", "child").await?;
    role_row(&other, "r3", "outsider").await?;
    client_role_row(&other, "c9", "r4", "foreign-client-role").await?;
    role_row(&other, "r5", "foreign-parent").await?;
    let path = composites_path("acme", "parent");

    for bad in ["r3", "r4", "missing", "a%00b"] {
        app.post(&path)
            .token(&token)
            .json(json!([{ "id": "r2" }, { "id": bad }]))
            .await
            .assert_status(404);
        app.delete(&path)
            .token(&token)
            .json(json!([{ "id": bad }]))
            .await
            .assert_status(404);
    }
    assert_eq!(child_count("r1").await?, 0);

    app.post(composites_path("acme", "missing"))
        .token(&token)
        .json(json!([{ "id": "r2" }]))
        .await
        .assert_status(404);
    app.post(composites_path("acme", "foreign-parent"))
        .token(&token)
        .json(json!([{ "id": "r2" }]))
        .await
        .assert_status(404);
    app.get(composites_path("acme", "foreign-parent"))
        .token(&token)
        .await
        .assert_status(404);
    app.get(composites_path("nope", "parent"))
        .token(&token)
        .await
        .assert_status(404);
    assert_eq!(child_count("r5").await?, 0);

    for body in [
        json!({ "id": "r2" }),
        json!(["r2"]),
        json!([{ "name": "child" }]),
        json!([{ "id": 5 }]),
        json!([null]),
        json!("text"),
        json!(
            (0..1001)
                .map(|index| json!({ "id": format!("n{index}") }))
                .collect::<Vec<_>>()
        ),
    ] {
        app.post(&path)
            .token(&token)
            .json(body.clone())
            .await
            .assert_status(400);
        app.delete(&path).token(&token).json(body).await.assert_status(400);
    }
    app.post(&path).token(&token).body("{nope").await.assert_status(400);
    assert_eq!(child_count("r1").await?, 0);

    Ok(())
}

async fn user_row(realm: &Realm, id: &str, username: &str) -> laravel::Result<UserEntity> {
    create!(UserEntity {
        id: id,
        username: username,
        first_name: "Jo",
        realm_id: realm.id.clone(),
        enabled: true,
        email_constraint: uuid::Uuid::new_v4().to_string()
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

#[laravel::test]
async fn holder_routes_require_a_token_and_a_known_role(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    role_row(&acme, "r1", "viewer").await?;
    role_row(&other, "r2", "outsider").await?;
    client_role_row(&acme, "c1", "r3", "manager").await?;

    for tail in ["users", "groups"] {
        app.get(format!("/admin/realms/acme/roles/viewer/{tail}"))
            .await
            .assert_status(401);
        for name in ["missing", "outsider", "manager", "a%00b"] {
            let response = app
                .get(format!("/admin/realms/acme/roles/{name}/{tail}"))
                .token(&token)
                .await;
            response.assert_status(404);
            assert_eq!(response.json()["errorMessage"], "Role not found.");
        }
        app.get(format!("/admin/realms/nope/roles/viewer/{tail}"))
            .token(&token)
            .await
            .assert_status(404);
    }

    Ok(())
}

#[laravel::test]
async fn an_admin_lists_users_with_a_role(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    role_row(&acme, "r1", "viewer").await?;
    role_row(&acme, "r2", "editor").await?;
    user_row(&acme, "u2", "zed").await?;
    user_row(&acme, "u1", "amy").await?;
    user_row(&acme, "u3", "via-group").await?;
    user_row(&acme, "u4", "via-composite").await?;
    user_row(&other, "u9", "stranger").await?;
    for user in ["u1", "u2", "u9"] {
        db::table("user_role_mapping")
            .insert(values! { role_id: "r1", user_id: user })
            .await?;
    }
    db::table("user_role_mapping")
        .insert(values! { role_id: "r2", user_id: "u4" })
        .await?;
    db::table("composite_role")
        .insert(values! { composite: "r2", child_role: "r1" })
        .await?;
    group_row(&acme, "g1", "staff", " ").await?;
    db::table("group_role_mapping")
        .insert(values! { role_id: "r1", group_id: "g1" })
        .await?;
    db::table("user_group_membership")
        .insert(values! { group_id: "g1", user_id: "u3" })
        .await?;
    let path = "/admin/realms/acme/roles/viewer/users";
    let usernames = |users: &serde_json::Value| -> Vec<String> {
        users
            .as_array()
            .expect("a list")
            .iter()
            .map(|user| user["username"].as_str().expect("a name").to_string())
            .collect()
    };

    let response = app.get(path).token(&token).await;
    response.assert_status(200);
    let users = response.json();
    assert_eq!(usernames(&users), ["amy", "zed"]);
    assert_eq!(users[0]["id"], "u1");
    assert_eq!(users[0]["firstName"], "Jo");
    assert!(users[0].get("attributes").is_none() || users[0]["attributes"].is_object());

    let brief = app
        .get(format!("{path}?briefRepresentation=true"))
        .token(&token)
        .await
        .json();
    assert!(brief[0].get("attributes").is_none());
    assert!(brief[0].get("createdTimestamp").is_none());
    let full = app
        .get(format!("{path}?briefRepresentation=false"))
        .token(&token)
        .await
        .json();
    assert!(full[0]["attributes"].is_object());

    assert_eq!(
        usernames(&app.get(format!("{path}?first=1&max=1")).token(&token).await.json()),
        ["zed"]
    );
    assert_eq!(
        usernames(&app.get(format!("{path}?max=0")).token(&token).await.json()).len(),
        2
    );
    assert!(usernames(&app.get(format!("{path}?first=5")).token(&token).await.json()).is_empty());

    Ok(())
}

#[laravel::test]
async fn an_admin_lists_groups_with_a_role(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    role_row(&acme, "r1", "viewer").await?;
    group_row(&acme, "g1", "staff", " ").await?;
    group_row(&acme, "g2", "ops", "g1").await?;
    group_row(&acme, "g3", "unrelated", " ").await?;
    group_row(&other, "g9", "foreign", " ").await?;
    for group in ["g1", "g2", "g9"] {
        db::table("group_role_mapping")
            .insert(values! { role_id: "r1", group_id: group })
            .await?;
    }
    db::table("group_attribute")
        .insert(values! { id: "a1", group_id: "g2", name: "region", value: "eu" })
        .await?;
    let path = "/admin/realms/acme/roles/viewer/groups";

    let brief = app.get(path).token(&token).await.json();
    let names: Vec<_> = brief
        .as_array()
        .expect("a list")
        .iter()
        .map(|group| group["name"].clone())
        .collect();
    assert_eq!(names, [json!("ops"), json!("staff")]);
    assert_eq!(brief[0]["path"], "/staff/ops");
    assert!(brief[0].get("attributes").is_none());
    let full = app
        .get(format!("{path}?briefRepresentation=false"))
        .token(&token)
        .await
        .json();
    assert_eq!(full[0]["attributes"], json!({ "region": ["eu"] }));
    assert_eq!(full[0]["parentId"], "g1");

    let paged = app.get(format!("{path}?first=1&max=5")).token(&token).await.json();
    assert_eq!(paged.as_array().expect("a list").len(), 1);

    Ok(())
}

#[laravel::test]
async fn holders_page_stably(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    role_row(&acme, "r1", "viewer").await?;
    for index in 0..30 {
        group_row(&acme, &format!("p{index:02}"), &format!("parent{index:02}"), " ").await?;
        group_row(&acme, &format!("g{index:02}"), "admins", &format!("p{index:02}")).await?;
        db::table("group_role_mapping")
            .insert(values! { role_id: "r1", group_id: format!("g{index:02}") })
            .await?;
    }
    let mut seen = Vec::new();

    for first in (0..30).step_by(7) {
        let page = app
            .get(format!("/admin/realms/acme/roles/viewer/groups?first={first}&max=7"))
            .token(&token)
            .await
            .json();
        seen.extend(
            page.as_array()
                .expect("a list")
                .iter()
                .map(|group| group["id"].as_str().expect("an id").to_string()),
        );
    }
    seen.sort();
    seen.dedup();

    assert_eq!(seen.len(), 30);

    Ok(())
}

#[laravel::test]
async fn adding_many_children_in_one_chain_stays_fast(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    role_row(&acme, "parent", "parent").await?;
    let count = 400;
    for index in 0..count {
        role_row(&acme, &format!("x{index}"), &format!("x{index}")).await?;
    }
    for index in 0..count - 1 {
        db::table("composite_role")
            .insert(values! { composite: format!("x{index}"), child_role: format!("x{}", index + 1) })
            .await?;
    }
    let children: Vec<_> = (0..count).map(|index| json!({ "id": format!("x{index}") })).collect();

    let started = std::time::Instant::now();
    app.post(composites_path("acme", "parent"))
        .token(&token)
        .json(json!(children))
        .await
        .assert_status(204);

    assert!(started.elapsed().as_secs() < 5, "took {:?}", started.elapsed());
    assert_eq!(child_count("parent").await?, count as u64);

    let mut cyclic: Vec<_> = vec![json!({ "id": "x0" })];
    cyclic.push(json!({ "id": "x399" }));
    app.post(composites_path("acme", "x399"))
        .token(&token)
        .json(json!(cyclic))
        .await
        .assert_status(400);

    Ok(())
}

#[laravel::test]
async fn dot_segment_names_are_rejected(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;
    let before = snapshot().await?;

    for name in [".", "..", " .. "] {
        app.post("/admin/realms/acme/roles")
            .token(&token)
            .json(json!({ "name": name }))
            .await
            .assert_status(400);
    }
    app.post("/admin/realms/acme/roles")
        .token(&token)
        .json(json!({ "name": "..." }))
        .await
        .assert_status(201);
    app.put("/admin/realms/acme/roles/...")
        .token(&token)
        .json(json!({ "name": ".." }))
        .await
        .assert_status(400);

    assert_eq!(
        snapshot().await?.iter().map(|(_, n)| n).sum::<u64>(),
        before.iter().map(|(_, n)| n).sum::<u64>() + 1
    );

    Ok(())
}
