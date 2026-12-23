use app::actions::auth::seed::seed_admin;
use app::models::{Client, KeycloakGroup, KeycloakRole, Realm, UserEntity};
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

async fn mapped_names(app: &Application, token: &str, path: &str) -> Vec<String> {
    let response = app.get(path).token(token).await;
    response.assert_status(200);

    names(&response.json())
}

async fn mapping_count(user: &str) -> laravel::Result<u64> {
    db::table("user_role_mapping")
        .filter(db::col("user_id").eq(user))
        .count()
        .await
}

const REALM_PATH: &str = "/admin/realms/acme/users/u1/role-mappings/realm";

#[laravel::test]
async fn an_admin_adds_realm_roles_to_a_user(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    user_row(&acme, "u1", "jo").await?;
    role_row(&acme, "r1", "viewer").await?;
    role_row(&acme, "r2", "editor").await?;

    app.post(REALM_PATH)
        .token(&token)
        .json(json!([{"id": "r1", "name": "viewer"}, {"id": "r2", "name": "editor"}]))
        .await
        .assert_status(204);
    assert_eq!(mapped_names(&app, &token, REALM_PATH).await, ["editor", "viewer"]);

    app.post(REALM_PATH)
        .token(&token)
        .json(json!([{"id": "r1", "name": "viewer"}, {"id": "r1", "name": "viewer", "description": "x"}]))
        .await
        .assert_status(204);
    assert_eq!(mapping_count("u1").await?, 2);

    app.post(REALM_PATH)
        .token(&token)
        .json(json!([]))
        .await
        .assert_status(204);
    assert_eq!(mapping_count("u1").await?, 2);

    Ok(())
}

#[laravel::test]
async fn removing_roles_follows_keycloaks_rules(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    user_row(&acme, "u1", "jo").await?;
    client_row(&acme, "c1", "shop").await?;
    for (id, name) in [("r1", "a"), ("r2", "b"), ("r3", "c"), ("r4", "d")] {
        role_row(&acme, id, name).await?;
    }
    client_role_row(&acme, "c1", "cr1", "sell").await?;
    for role in ["r1", "r2", "r3", "cr1"] {
        map_to_user("u1", role).await?;
    }

    app.delete(REALM_PATH)
        .token(&token)
        .json(json!([{"id": "r1", "name": "a"}, {"id": "r4", "name": "d"}]))
        .await
        .assert_status(204);
    assert_eq!(mapped_names(&app, &token, REALM_PATH).await, ["b", "c"]);

    let unknown = app
        .delete(REALM_PATH)
        .token(&token)
        .json(json!([{"id": "r2", "name": "b"}, {"id": "nope", "name": "x"}]))
        .await;
    unknown.assert_status(404);
    assert_eq!(unknown.json()["errorMessage"], "Role not found.");
    assert_eq!(mapped_names(&app, &token, REALM_PATH).await, ["b", "c"]);

    app.delete(REALM_PATH)
        .token(&token)
        .json(json!([]))
        .await
        .assert_status(204);
    assert_eq!(mapped_names(&app, &token, REALM_PATH).await, ["b", "c"]);

    app.delete(REALM_PATH).token(&token).await.assert_status(204);
    assert!(mapped_names(&app, &token, REALM_PATH).await.is_empty());
    assert_eq!(mapping_count("u1").await?, 1);

    Ok(())
}

#[laravel::test]
async fn foreign_and_mismatched_roles_are_404(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    user_row(&acme, "u1", "jo").await?;
    user_row(&other, "u9", "outsider").await?;
    client_row(&acme, "c1", "shop").await?;
    role_row(&acme, "r1", "viewer").await?;
    role_row(&other, "r9", "foreign").await?;
    client_role_row(&acme, "c1", "cr1", "sell").await?;

    for roles in [
        json!([{"id": "r1", "name": "viewer"}, {"id": "r9", "name": "foreign"}]),
        json!([{"id": "r1", "name": "viewer"}, {"id": "cr1", "name": "sell"}]),
        json!([{"id": "r1", "name": "wrong"}]),
        json!([{"id": "r1", "name": "viewer"}, {"id": "\u{0}", "name": "viewer"}]),
    ] {
        let response = app.post(REALM_PATH).token(&token).json(roles).await;
        response.assert_status(404);
        assert_eq!(response.json()["errorMessage"], "Role not found.");
        assert_eq!(mapping_count("u1").await?, 0);
    }

    for path in [
        "/admin/realms/acme/users/u9/role-mappings/realm",
        "/admin/realms/acme/users/missing/role-mappings/realm",
    ] {
        let post = app
            .post(path)
            .token(&token)
            .json(json!([{"id": "r1", "name": "viewer"}]))
            .await;
        post.assert_status(404);
        assert_eq!(post.json()["errorMessage"], "User not found.");
        app.delete(path).token(&token).await.assert_status(404);
    }
    assert_eq!(mapping_count("u9").await?, 0);

    Ok(())
}

#[laravel::test]
async fn invalid_role_lists_are_400(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    user_row(&acme, "u1", "jo").await?;
    role_row(&acme, "r1", "viewer").await?;
    let many: Vec<_> = (0..1001).map(|_| json!({"id": "r1", "name": "viewer"})).collect();

    for roles in [
        json!({"id": "r1", "name": "viewer"}),
        json!("r1"),
        json!(null),
        json!([null]),
        json!(["r1"]),
        json!([{"name": "viewer"}]),
        json!([{"id": "r1"}]),
        json!([{"id": 1, "name": "viewer"}]),
        json!([{"id": "r1", "name": ["viewer"]}]),
        json!(many),
    ] {
        app.post(REALM_PATH)
            .token(&token)
            .json(roles.clone())
            .await
            .assert_status(400);
        app.delete(REALM_PATH)
            .token(&token)
            .json(roles)
            .await
            .assert_status(400);
    }

    app.post(REALM_PATH).token(&token).await.assert_status(400);
    app.post(REALM_PATH).token(&token).body("{").await.assert_status(400);
    app.delete(REALM_PATH).token(&token).body("{").await.assert_status(400);
    assert_eq!(mapping_count("u1").await?, 0);

    Ok(())
}

#[laravel::test]
async fn deleting_a_user_still_works_with_mappings(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    user_row(&acme, "u1", "jo").await?;
    user_row(&acme, "u2", "al").await?;
    role_row(&acme, "r1", "viewer").await?;
    map_to_user("u1", "r1").await?;
    map_to_user("u2", "r1").await?;

    app.delete("/admin/realms/acme/users/u1")
        .token(&token)
        .await
        .assert_status(204);

    assert_eq!(mapping_count("u1").await?, 0);
    assert_eq!(mapping_count("u2").await?, 1);
    assert!(KeycloakRole::first_where(KeycloakRole::id.eq("r1")).await?.is_some());

    Ok(())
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

async fn composite(parent: &str, child: &str) -> laravel::Result<()> {
    db::table("composite_role")
        .insert(values! { composite: parent, child_role: child })
        .await?;

    Ok(())
}

async fn map_to_group(group: &str, role: &str) -> laravel::Result<()> {
    db::table("group_role_mapping")
        .insert(values! { role_id: role, group_id: group })
        .await?;

    Ok(())
}

async fn join(group: &str, user: &str) -> laravel::Result<()> {
    db::table("user_group_membership")
        .insert(values! { group_id: group, user_id: user })
        .await?;

    Ok(())
}

fn sorted(mut names: Vec<String>) -> Vec<String> {
    names.sort();
    names
}

#[laravel::test]
async fn effective_roles_follow_composites_and_groups(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    user_row(&acme, "u1", "jo").await?;
    client_row(&acme, "c1", "shop").await?;
    for (id, name) in [
        ("direct", "direct"),
        ("child", "child"),
        ("grandchild", "grandchild"),
        ("group-role", "group-role"),
        ("parent-role", "parent-role"),
        ("sibling-role", "sibling-role"),
        ("via-client", "via-client"),
        ("unrelated", "unrelated"),
    ] {
        role_row(&acme, id, name).await?;
    }
    client_role_row(&acme, "c1", "cr1", "sell").await?;
    map_to_user("u1", "direct").await?;
    composite("direct", "child").await?;
    composite("direct", "grandchild").await?;
    composite("child", "grandchild").await?;
    composite("grandchild", "cr1").await?;
    composite("cr1", "via-client").await?;

    group_row(&acme, "gp", "parent", " ").await?;
    group_row(&acme, "g1", "team", "gp").await?;
    group_row(&acme, "gs", "other", "gp").await?;
    map_to_group("g1", "group-role").await?;
    map_to_group("gp", "parent-role").await?;
    map_to_group("gs", "sibling-role").await?;
    join("g1", "u1").await?;

    let path = "/admin/realms/acme/users/u1/role-mappings/realm/composite";
    assert_eq!(
        sorted(mapped_names(&app, &token, path).await),
        [
            "child",
            "direct",
            "grandchild",
            "group-role",
            "parent-role",
            "via-client"
        ]
    );

    let roles = app.get(path).token(&token).await.json();
    assert!(roles[0].get("attributes").is_none());

    Ok(())
}

#[laravel::test]
async fn a_stored_cycle_does_not_hang_the_effective_list(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    user_row(&acme, "u1", "jo").await?;
    for (id, name) in [("a", "a"), ("b", "b"), ("c", "c")] {
        role_row(&acme, id, name).await?;
    }
    map_to_user("u1", "a").await?;
    composite("a", "b").await?;
    composite("b", "c").await?;
    composite("c", "a").await?;
    composite("c", "c").await?;

    let path = "/admin/realms/acme/users/u1/role-mappings/realm/composite";
    assert_eq!(mapped_names(&app, &token, path).await, ["a", "b", "c"]);

    Ok(())
}

#[laravel::test]
async fn assignable_roles_exclude_effective_roles(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    user_row(&acme, "u1", "jo").await?;
    client_row(&acme, "c1", "shop").await?;
    for (id, name) in [
        ("direct", "direct"),
        ("child", "child"),
        ("group-role", "group-role"),
        ("free", "free"),
        ("also-free", "also-free"),
    ] {
        role_row(&acme, id, name).await?;
    }
    client_role_row(&acme, "c1", "cr1", "sell").await?;
    map_to_user("u1", "direct").await?;
    composite("direct", "child").await?;
    group_row(&acme, "g1", "team", " ").await?;
    map_to_group("g1", "group-role").await?;
    join("g1", "u1").await?;

    let path = "/admin/realms/acme/users/u1/role-mappings/realm/available";
    let response = app.get(path).token(&token).await;
    response.assert_status(200);
    assert_eq!(names(&response.json()), ["also-free", "free"]);
    assert!(response.json()[0].get("attributes").is_none());

    Ok(())
}

#[laravel::test]
async fn effective_roles_can_include_attributes(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    user_row(&acme, "u1", "jo").await?;
    role_row(&acme, "r1", "viewer").await?;
    role_row(&acme, "r2", "other").await?;
    map_to_user("u1", "r1").await?;
    db::table("role_attribute")
        .insert(values! { id: "a1", role_id: "r1", name: "team", value: "red" })
        .await?;

    let base = "/admin/realms/acme/users/u1/role-mappings/realm";
    let full = app
        .get(format!("{base}/composite?briefRepresentation=false"))
        .token(&token)
        .await
        .json();
    assert_eq!(full[0]["attributes"]["team"], json!(["red"]));

    let available = app
        .get(format!("{base}/available?briefRepresentation=false"))
        .token(&token)
        .await
        .json();
    assert_eq!(available[0]["attributes"], json!({}));

    for path in ["composite", "available"] {
        app.get(format!("/admin/realms/acme/users/missing/role-mappings/realm/{path}"))
            .token(&token)
            .await
            .assert_status(404);
        app.get(format!("{base}/{path}")).await.assert_status(401);
    }

    Ok(())
}

const CLIENT_PATH: &str = "/admin/realms/acme/users/u1/role-mappings/clients/c1";

#[laravel::test]
async fn an_admin_manages_client_roles_of_a_user(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    user_row(&acme, "u1", "jo").await?;
    client_row(&acme, "c1", "shop").await?;
    client_row(&acme, "c2", "blog").await?;
    client_role_row(&acme, "c1", "cr1", "sell").await?;
    client_role_row(&acme, "c1", "cr2", "audit").await?;
    client_role_row(&acme, "c1", "cr3", "refund").await?;
    client_role_row(&acme, "c2", "cr4", "post").await?;
    role_row(&acme, "r1", "viewer").await?;
    map_to_user("u1", "cr4").await?;
    map_to_user("u1", "r1").await?;

    assert!(mapped_names(&app, &token, CLIENT_PATH).await.is_empty());

    app.post(CLIENT_PATH)
        .token(&token)
        .json(json!([{"id": "cr1", "name": "sell"}, {"id": "cr2", "name": "audit"}, {"id": "cr3", "name": "refund"}]))
        .await
        .assert_status(204);
    app.post(CLIENT_PATH)
        .token(&token)
        .json(json!([{"id": "cr1", "name": "sell"}]))
        .await
        .assert_status(204);
    assert_eq!(
        mapped_names(&app, &token, CLIENT_PATH).await,
        ["audit", "refund", "sell"]
    );
    assert_eq!(mapping_count("u1").await?, 5);

    app.delete(CLIENT_PATH)
        .token(&token)
        .json(json!([{"id": "cr1", "name": "sell"}]))
        .await
        .assert_status(204);
    assert_eq!(mapped_names(&app, &token, CLIENT_PATH).await, ["audit", "refund"]);

    app.delete(CLIENT_PATH).token(&token).await.assert_status(204);
    assert!(mapped_names(&app, &token, CLIENT_PATH).await.is_empty());
    assert_eq!(mapping_count("u1").await?, 2);

    app.post(CLIENT_PATH)
        .token(&token)
        .json(json!({}))
        .await
        .assert_status(400);
    app.delete(CLIENT_PATH).token(&token).body("{").await.assert_status(400);
    app.get(CLIENT_PATH).await.assert_status(401);

    Ok(())
}

#[laravel::test]
async fn foreign_and_mismatched_client_roles_are_404(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    user_row(&acme, "u1", "jo").await?;
    client_row(&acme, "c1", "shop").await?;
    client_row(&acme, "c2", "blog").await?;
    client_row(&other, "c9", "foreign").await?;
    client_role_row(&acme, "c1", "cr1", "sell").await?;
    client_role_row(&acme, "c2", "cr2", "post").await?;
    client_role_row(&other, "c9", "cr9", "alien").await?;
    role_row(&acme, "r1", "viewer").await?;

    for roles in [
        json!([{"id": "cr1", "name": "sell"}, {"id": "cr2", "name": "post"}]),
        json!([{"id": "cr1", "name": "sell"}, {"id": "r1", "name": "viewer"}]),
        json!([{"id": "cr1", "name": "sell"}, {"id": "cr9", "name": "alien"}]),
        json!([{"id": "cr1", "name": "post"}]),
    ] {
        let response = app.post(CLIENT_PATH).token(&token).json(roles.clone()).await;
        response.assert_status(404);
        assert_eq!(response.json()["errorMessage"], "Role not found.");
        app.delete(CLIENT_PATH)
            .token(&token)
            .json(roles)
            .await
            .assert_status(404);
        assert_eq!(mapping_count("u1").await?, 0);
    }

    let on_realm = app
        .post(REALM_PATH)
        .token(&token)
        .json(json!([{"id": "cr1", "name": "sell"}]))
        .await;
    on_realm.assert_status(404);

    Ok(())
}

#[laravel::test]
async fn client_level_assignable_and_effective_roles(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    user_row(&acme, "u1", "jo").await?;
    client_row(&acme, "c1", "shop").await?;
    client_row(&acme, "c2", "blog").await?;
    for (client, id, name) in [
        ("c1", "direct", "direct"),
        ("c1", "child", "child"),
        ("c1", "by-group", "by-group"),
        ("c1", "free", "free"),
        ("c2", "elsewhere", "elsewhere"),
        ("c2", "from-realm", "from-realm"),
    ] {
        client_role_row(&acme, client, id, name).await?;
    }
    role_row(&acme, "realm-role", "realm-role").await?;
    map_to_user("u1", "direct").await?;
    map_to_user("u1", "realm-role").await?;
    composite("direct", "child").await?;
    composite("realm-role", "from-realm").await?;
    group_row(&acme, "g1", "team", " ").await?;
    map_to_group("g1", "by-group").await?;
    join("g1", "u1").await?;

    let effective = mapped_names(&app, &token, &format!("{CLIENT_PATH}/composite")).await;
    assert_eq!(sorted(effective), ["by-group", "child", "direct"]);
    assert_eq!(
        mapped_names(&app, &token, &format!("{CLIENT_PATH}/available")).await,
        ["free"]
    );
    assert_eq!(
        mapped_names(
            &app,
            &token,
            "/admin/realms/acme/users/u1/role-mappings/clients/c2/composite"
        )
        .await,
        ["from-realm"]
    );

    let full = app
        .get(format!("{CLIENT_PATH}/composite?briefRepresentation=false"))
        .token(&token)
        .await
        .json();
    assert_eq!(full[0]["attributes"], json!({}));

    Ok(())
}

#[laravel::test]
async fn unknown_clients_are_404(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    user_row(&acme, "u1", "jo").await?;
    client_row(&other, "c9", "foreign").await?;

    for client in ["c9", "missing", "%00"] {
        let base = format!("/admin/realms/acme/users/u1/role-mappings/clients/{client}");

        for suffix in ["", "/available", "/composite"] {
            let response = app.get(format!("{base}{suffix}")).token(&token).await;
            response.assert_status(404);
            assert_eq!(response.json()["errorMessage"], "Client not found.", "{base}{suffix}");
        }

        app.post(&base).token(&token).json(json!([])).await.assert_status(404);
        app.delete(&base).token(&token).await.assert_status(404);
    }

    Ok(())
}

#[laravel::test]
async fn a_multipart_delete_is_rejected_not_treated_as_empty(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    user_row(&acme, "u1", "jo").await?;
    role_row(&acme, "r1", "viewer").await?;
    map_to_user("u1", "r1").await?;
    let form = "--XX\r\nContent-Disposition: form-data; name=\"id\"\r\n\r\nr1\r\n--XX--\r\n";

    app.delete(REALM_PATH)
        .token(&token)
        .header("Content-Type", "multipart/form-data; boundary=XX")
        .body(form)
        .await
        .assert_status(400);
    assert_eq!(mapping_count("u1").await?, 1);

    Ok(())
}
