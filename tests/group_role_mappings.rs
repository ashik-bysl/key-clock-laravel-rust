use app::actions::auth::seed::seed_admin;
use app::models::{Client, KeycloakGroup, KeycloakRole, Realm};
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

async fn map_to_group(group: &str, role: &str) -> laravel::Result<()> {
    db::table("group_role_mapping")
        .insert(values! { role_id: role, group_id: group })
        .await?;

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

fn sorted(mut names: Vec<String>) -> Vec<String> {
    names.sort();
    names
}

fn names(roles: &serde_json::Value) -> Vec<String> {
    roles
        .as_array()
        .expect("a list")
        .iter()
        .map(|role| role["name"].as_str().expect("a name").to_string())
        .collect()
}

async fn mapped_names(app: &Application, token: &str, path: &str) -> Vec<String> {
    let response = app.get(path).token(token).await;
    response.assert_status(200);

    names(&response.json())
}

async fn mapping_count(group: &str) -> laravel::Result<u64> {
    db::table("group_role_mapping")
        .filter(db::col("group_id").eq(group))
        .count()
        .await
}

const REALM_PATH: &str = "/admin/realms/acme/groups/g1/role-mappings/realm";

#[laravel::test]
async fn group_role_mapping_routes_require_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    for suffix in ["", "/realm", "/realm/available", "/realm/composite"] {
        app.get(format!("/admin/realms/master/groups/g1/role-mappings{suffix}"))
            .await
            .assert_status(401);
    }
    app.post("/admin/realms/master/groups/g1/role-mappings/realm")
        .json(json!([]))
        .await
        .assert_status(401);
    app.delete("/admin/realms/master/groups/g1/role-mappings/realm")
        .await
        .assert_status(401);

    Ok(())
}

#[laravel::test]
async fn an_admin_lists_and_changes_the_realm_roles_of_a_group(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    group_row(&acme, "g1", "team", " ").await?;
    group_row(&acme, "g2", "other", " ").await?;
    client_row(&acme, "c1", "shop").await?;
    for (id, name) in [("r1", "viewer"), ("r2", "editor"), ("r3", "admin")] {
        role_row(&acme, id, name).await?;
    }
    client_role_row(&acme, "c1", "cr1", "sell").await?;
    map_to_group("g1", "cr1").await?;
    map_to_group("g2", "r3").await?;

    let all = app
        .get("/admin/realms/acme/groups/g1/role-mappings")
        .token(&token)
        .await;
    all.assert_status(200);
    assert!(all.json().get("realmMappings").is_none());
    assert_eq!(all.json()["clientMappings"]["shop"]["mappings"][0]["name"], "sell");

    app.post(REALM_PATH)
        .token(&token)
        .json(json!([{"id": "r1", "name": "viewer"}, {"id": "r2", "name": "editor"}]))
        .await
        .assert_status(204);
    app.post(REALM_PATH)
        .token(&token)
        .json(json!([{"id": "r1", "name": "viewer"}]))
        .await
        .assert_status(204);
    assert_eq!(mapped_names(&app, &token, REALM_PATH).await, ["editor", "viewer"]);

    let all = app
        .get("/admin/realms/acme/groups/g1/role-mappings")
        .token(&token)
        .await
        .json();
    assert_eq!(names(&all["realmMappings"]), ["editor", "viewer"]);

    app.delete(REALM_PATH)
        .token(&token)
        .json(json!([{"id": "r1", "name": "viewer"}, {"id": "r3", "name": "admin"}]))
        .await
        .assert_status(204);
    assert_eq!(mapped_names(&app, &token, REALM_PATH).await, ["editor"]);
    assert_eq!(mapping_count("g2").await?, 1);

    let missing = app
        .delete(REALM_PATH)
        .token(&token)
        .json(json!([{"id": "r2", "name": "editor"}, {"id": "nope", "name": "x"}]))
        .await;
    missing.assert_status(404);
    assert_eq!(mapped_names(&app, &token, REALM_PATH).await, ["editor"]);

    app.post(REALM_PATH)
        .token(&token)
        .json(json!("r1"))
        .await
        .assert_status(400);
    app.delete(REALM_PATH)
        .token(&token)
        .json(json!([]))
        .await
        .assert_status(204);
    assert_eq!(mapped_names(&app, &token, REALM_PATH).await, ["editor"]);

    app.delete(REALM_PATH).token(&token).await.assert_status(204);
    assert!(mapped_names(&app, &token, REALM_PATH).await.is_empty());
    assert_eq!(mapping_count("g1").await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_group_inherits_roles_of_its_ancestors(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    group_row(&acme, "top", "top", " ").await?;
    group_row(&acme, "mid", "mid", "top").await?;
    group_row(&acme, "g1", "leaf", "mid").await?;
    group_row(&acme, "sib", "sibling", "mid").await?;
    for (id, name) in [
        ("own", "own"),
        ("from-mid", "from-mid"),
        ("from-top", "from-top"),
        ("child", "child"),
        ("from-sibling", "from-sibling"),
        ("free", "free"),
    ] {
        role_row(&acme, id, name).await?;
    }
    map_to_group("g1", "own").await?;
    map_to_group("mid", "from-mid").await?;
    map_to_group("top", "from-top").await?;
    map_to_group("sib", "from-sibling").await?;
    composite("from-top", "child").await?;

    let effective = mapped_names(&app, &token, &format!("{REALM_PATH}/composite")).await;
    assert_eq!(sorted(effective), ["child", "from-mid", "from-top", "own"]);
    assert_eq!(
        mapped_names(&app, &token, &format!("{REALM_PATH}/available")).await,
        ["free", "from-sibling"]
    );
    assert_eq!(mapped_names(&app, &token, REALM_PATH).await, ["own"]);

    let full = app
        .get(format!("{REALM_PATH}/composite?briefRepresentation=false"))
        .token(&token)
        .await
        .json();
    assert!(full[0]["attributes"].is_object());

    Ok(())
}

#[laravel::test]
async fn foreign_and_mismatched_roles_are_404(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    group_row(&acme, "g1", "team", " ").await?;
    group_row(&other, "g9", "outsider", " ").await?;
    client_row(&acme, "c1", "shop").await?;
    role_row(&acme, "r1", "viewer").await?;
    role_row(&other, "r9", "foreign").await?;
    client_role_row(&acme, "c1", "cr1", "sell").await?;

    for roles in [
        json!([{"id": "r1", "name": "viewer"}, {"id": "r9", "name": "foreign"}]),
        json!([{"id": "r1", "name": "viewer"}, {"id": "cr1", "name": "sell"}]),
        json!([{"id": "r1", "name": "wrong"}]),
    ] {
        let response = app.post(REALM_PATH).token(&token).json(roles).await;
        response.assert_status(404);
        assert_eq!(response.json()["errorMessage"], "Role not found.");
        assert_eq!(mapping_count("g1").await?, 0);
    }

    let path = "/admin/realms/acme/groups/g9/role-mappings/realm";
    app.post(path)
        .token(&token)
        .json(json!([{"id": "r1", "name": "viewer"}]))
        .await
        .assert_status(404);
    app.delete(path).token(&token).await.assert_status(404);
    assert_eq!(mapping_count("g9").await?, 0);

    Ok(())
}

#[laravel::test]
async fn deleting_a_group_still_works_with_mappings(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    group_row(&acme, "g1", "team", " ").await?;
    group_row(&acme, "g2", "other", " ").await?;
    role_row(&acme, "r1", "viewer").await?;
    map_to_group("g1", "r1").await?;
    map_to_group("g2", "r1").await?;

    app.delete("/admin/realms/acme/groups/g1")
        .token(&token)
        .await
        .assert_status(204);

    assert_eq!(mapping_count("g1").await?, 0);
    assert_eq!(mapping_count("g2").await?, 1);
    assert!(KeycloakRole::first_where(KeycloakRole::id.eq("r1")).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn unknown_owners_are_404(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    group_row(&acme, "g1", "team", " ").await?;
    group_row(&other, "g9", "outsider", " ").await?;

    for group in ["g9", "missing", "%00"] {
        for suffix in ["", "/realm", "/realm/available", "/realm/composite"] {
            let path = format!("/admin/realms/acme/groups/{group}/role-mappings{suffix}");
            let response = app.get(&path).token(&token).await;
            response.assert_status(404);
            assert_eq!(response.json()["errorMessage"], "Group not found.", "{path}");
        }
    }

    let response = app
        .get("/admin/realms/missing/groups/g1/role-mappings/realm")
        .token(&token)
        .await;
    response.assert_status(404);
    assert_eq!(response.json()["errorMessage"], "Realm not found.");

    Ok(())
}

const CLIENT_PATH: &str = "/admin/realms/acme/groups/g1/role-mappings/clients/c1";

#[laravel::test]
async fn an_admin_manages_client_roles_of_a_group(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    group_row(&acme, "top", "top", " ").await?;
    group_row(&acme, "g1", "team", "top").await?;
    client_row(&acme, "c1", "shop").await?;
    client_row(&acme, "c2", "blog").await?;
    for (id, name) in [
        ("cr1", "sell"),
        ("cr2", "audit"),
        ("cr3", "refund"),
        ("cr5", "inherited"),
    ] {
        client_role_row(&acme, "c1", id, name).await?;
    }
    client_role_row(&acme, "c2", "cr4", "post").await?;
    role_row(&acme, "r1", "viewer").await?;
    map_to_group("g1", "cr4").await?;
    map_to_group("g1", "r1").await?;
    map_to_group("top", "cr5").await?;

    assert!(mapped_names(&app, &token, CLIENT_PATH).await.is_empty());

    app.post(CLIENT_PATH)
        .token(&token)
        .json(json!([{"id": "cr1", "name": "sell"}, {"id": "cr2", "name": "audit"}]))
        .await
        .assert_status(204);
    app.post(CLIENT_PATH)
        .token(&token)
        .json(json!([{"id": "cr1", "name": "sell"}]))
        .await
        .assert_status(204);
    assert_eq!(mapped_names(&app, &token, CLIENT_PATH).await, ["audit", "sell"]);
    assert_eq!(mapping_count("g1").await?, 4);

    assert_eq!(
        sorted(mapped_names(&app, &token, &format!("{CLIENT_PATH}/composite")).await),
        ["audit", "inherited", "sell"]
    );
    assert_eq!(
        mapped_names(&app, &token, &format!("{CLIENT_PATH}/available")).await,
        ["refund"]
    );

    app.delete(CLIENT_PATH)
        .token(&token)
        .json(json!([{"id": "cr1", "name": "sell"}]))
        .await
        .assert_status(204);
    assert_eq!(mapped_names(&app, &token, CLIENT_PATH).await, ["audit"]);

    app.delete(CLIENT_PATH).token(&token).await.assert_status(204);
    assert!(mapped_names(&app, &token, CLIENT_PATH).await.is_empty());
    assert_eq!(mapping_count("g1").await?, 2);

    let all = app
        .get("/admin/realms/acme/groups/g1/role-mappings")
        .token(&token)
        .await
        .json();
    assert_eq!(all["clientMappings"]["blog"]["mappings"][0]["name"], "post");

    app.post(CLIENT_PATH)
        .token(&token)
        .json(json!({}))
        .await
        .assert_status(400);
    app.get(CLIENT_PATH).await.assert_status(401);

    Ok(())
}

#[laravel::test]
async fn foreign_and_mismatched_client_roles_are_404(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    group_row(&acme, "g1", "team", " ").await?;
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
        assert_eq!(mapping_count("g1").await?, 0);
    }

    Ok(())
}

#[laravel::test]
async fn unknown_clients_are_404(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    group_row(&acme, "g1", "team", " ").await?;
    client_row(&other, "c9", "foreign").await?;

    for client in ["c9", "missing", "%00"] {
        let base = format!("/admin/realms/acme/groups/g1/role-mappings/clients/{client}");

        for suffix in ["", "/available", "/composite"] {
            let response = app.get(format!("{base}{suffix}")).token(&token).await;
            response.assert_status(404);
            assert_eq!(response.json()["errorMessage"], "Client not found.", "{base}{suffix}");
        }

        app.post(&base).token(&token).json(json!([])).await.assert_status(404);
        app.delete(&base).token(&token).await.assert_status(404);
    }

    let missing_group = app
        .get("/admin/realms/acme/groups/missing/role-mappings/clients/c9")
        .token(&token)
        .await;
    missing_group.assert_status(404);
    assert_eq!(missing_group.json()["errorMessage"], "Group not found.");

    Ok(())
}
