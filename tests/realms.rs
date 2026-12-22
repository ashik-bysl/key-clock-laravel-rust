use app::actions::auth::keys::{active_signing_key, create_signing_key};
use app::actions::auth::password::set_password;
use app::actions::auth::seed::seed_admin;
use app::models::{
    Client, ClientSession, KeycloakGroup, KeycloakRole, Realm, RealmAttribute, UserEntity, UserRoleMapping, UserSession,
};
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

async fn attribute(realm: &Realm, name: &str, value: &str) -> laravel::Result<()> {
    create!(RealmAttribute {
        name: name,
        realm_id: realm.id.clone(),
        value: value
    })
    .await?;

    Ok(())
}

#[laravel::test]
async fn listing_realms_requires_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.get("/admin/realms").await.assert_status(401);

    Ok(())
}

#[laravel::test]
async fn an_admin_lists_every_realm(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;

    let response = app.get("/admin/realms").token(&token).await;
    response.assert_status(200);

    let names: Vec<_> = response
        .json()
        .as_array()
        .expect("an array")
        .iter()
        .map(|realm| realm["realm"].clone())
        .collect();
    assert_eq!(names, vec![json!("acme"), json!("master")]);

    Ok(())
}

#[laravel::test]
async fn brief_representation_has_only_the_short_fields(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    attribute(&acme, "displayName", "Acme").await?;

    let response = app.get("/admin/realms?briefRepresentation=true").token(&token).await;
    response.assert_status(200);

    let realm = &response.json()[0];
    assert_eq!(realm["realm"], "acme");
    assert_eq!(realm["displayName"], "Acme");
    assert_eq!(realm["enabled"], true);
    assert!(realm["id"].is_string());
    assert!(realm.get("accessTokenLifespan").is_none());

    Ok(())
}

#[laravel::test]
async fn getting_a_realm_returns_its_top_level_fields(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    attribute(&acme, "displayName", "Acme").await?;
    laravel::db::table("realm")
        .filter(laravel::db::col("id").eq(acme.id.as_str()))
        .update(laravel::db::values! { access_token_lifespan: 300 })
        .await?;

    let response = app.get("/admin/realms/acme").token(&token).await;
    response.assert_status(200);

    let body = response.json();
    assert_eq!(body["id"], acme.id);
    assert_eq!(body["realm"], "acme");
    assert_eq!(body["accessTokenLifespan"], 300);
    assert_eq!(body["displayName"], "Acme");
    for hidden in ["users", "clients", "roles", "privateKey"] {
        assert!(body.get(hidden).is_none(), "{hidden} must not be returned");
    }

    Ok(())
}

#[laravel::test]
async fn attribute_backed_fields_keep_their_type(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    attribute(&acme, "bruteForceProtected", "true").await?;
    attribute(&acme, "failureFactor", "30").await?;
    attribute(&acme, "custom", "x").await?;

    let body = app.get("/admin/realms/acme").token(&token).await.json();

    assert_eq!(body["bruteForceProtected"], true);
    assert_eq!(body["failureFactor"], 30);
    assert_eq!(body["attributes"]["custom"], "x");
    assert!(body["attributes"].get("failureFactor").is_none());

    Ok(())
}

#[laravel::test]
async fn getting_a_realm_requires_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.get("/admin/realms/master").await.assert_status(401);

    Ok(())
}

#[laravel::test]
async fn an_unknown_realm_is_a_404(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;

    let response = app.get("/admin/realms/nope").token(&token).await;
    response.assert_status(404);
    assert!(response.json()["errorMessage"].is_string());

    Ok(())
}

#[laravel::test]
async fn creating_a_realm_requires_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.post("/admin/realms")
        .json(json!({ "realm": "acme" }))
        .await
        .assert_status(401);

    Ok(())
}

#[laravel::test]
async fn an_admin_creates_a_realm(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;

    let response = app
        .post("/admin/realms")
        .token(&token)
        .json(json!({ "realm": "acme", "enabled": true, "accessTokenLifespan": 300, "displayName": "Acme" }))
        .await;
    response.assert_status(201);
    response.assert_header("Location", &format!("{}/admin/realms/acme", laravel::config().app.url));

    let body = app.get("/admin/realms/acme").token(&token).await.json();
    assert_eq!(body["enabled"], true);
    assert_eq!(body["accessTokenLifespan"], 300);
    assert_eq!(body["displayName"], "Acme");

    let realm = Realm::first_where(Realm::name.eq("acme")).await?.expect("the realm");
    assert!(active_signing_key(&realm.id).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn a_new_realm_can_issue_tokens_once_it_has_a_client_and_user(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    app.post("/admin/realms")
        .token(&token)
        .json(json!({ "realm": "acme", "enabled": true }))
        .await
        .assert_status(201);
    let realm = Realm::first_where(Realm::name.eq("acme")).await?.expect("the realm");
    create!(Client {
        id: "client-1",
        client_id: "web",
        realm_id: realm.id.clone(),
        enabled: true,
        public_client: true,
        direct_access_grants_enabled: true,
        protocol: "openid-connect",
    })
    .await?;
    let user = create!(UserEntity {
        id: "user-1",
        username: "jo",
        realm_id: realm.id.clone(),
        enabled: true
    })
    .await?;
    set_password(&user.id, "secret").await?;

    app.post("/realms/acme/protocol/openid-connect/token")
        .form([
            ("grant_type", "password"),
            ("client_id", "web"),
            ("username", "jo"),
            ("password", "secret"),
        ])
        .await
        .assert_status(200);

    Ok(())
}

#[laravel::test]
async fn a_used_name_is_a_conflict(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    app.post("/admin/realms")
        .token(&token)
        .json(json!({ "realm": "acme" }))
        .await
        .assert_status(201);

    let response = app
        .post("/admin/realms")
        .token(&token)
        .json(json!({ "realm": "acme" }))
        .await;
    response.assert_status(409);
    assert!(response.json()["errorMessage"].is_string());
    assert_eq!(Realm::query().filter(Realm::name.eq("acme")).count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn invalid_bodies_are_rejected(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;

    for body in [
        json!([]),
        json!("x"),
        json!({}),
        json!({ "realm": "a", "enabled": "yes" }),
        json!({ "realm": 5 }),
    ] {
        let response = app.post("/admin/realms").token(&token).json(body.clone()).await;
        response.assert_status(400);
        assert!(response.json()["errorMessage"].is_string(), "no message for {body}");
    }

    assert_eq!(Realm::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_body_that_is_not_json_is_rejected(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;

    app.post("/admin/realms")
        .token(&token)
        .body("not json")
        .await
        .assert_status(400);

    Ok(())
}

#[laravel::test]
async fn names_with_a_slash_or_blank_are_rejected(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;

    for name in ["a/b", "", "   "] {
        app.post("/admin/realms")
            .token(&token)
            .json(json!({ "realm": name }))
            .await
            .assert_status(400);
    }

    assert_eq!(Realm::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn nested_collections_are_ignored_on_create(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;

    app.post("/admin/realms")
        .token(&token)
        .json(json!({ "realm": "acme", "users": [{ "username": "x" }], "clients": [{ "clientId": "c" }] }))
        .await
        .assert_status(201);

    assert_eq!(UserEntity::query().count().await?, 1);
    assert_eq!(Client::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn updating_a_realm_requires_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.put("/admin/realms/master")
        .json(json!({ "realm": "master" }))
        .await
        .assert_status(401);

    Ok(())
}

#[laravel::test]
async fn an_admin_updates_top_level_fields(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;

    app.put("/admin/realms/acme")
        .token(&token)
        .json(json!({ "realm": "acme", "accessTokenLifespan": 900, "bruteForceProtected": true, "attributes": { "k": "v" } }))
        .await
        .assert_status(204);

    let body = app.get("/admin/realms/acme").token(&token).await.json();
    assert_eq!(body["accessTokenLifespan"], 900);
    assert_eq!(body["bruteForceProtected"], true);
    assert_eq!(body["attributes"]["k"], "v");

    Ok(())
}

#[laravel::test]
async fn update_does_not_touch_fields_that_are_absent(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    attribute(&acme, "displayName", "Acme").await?;
    app.put("/admin/realms/acme")
        .token(&token)
        .json(json!({ "accessTokenLifespan": 900 }))
        .await
        .assert_status(204);

    app.put("/admin/realms/acme")
        .token(&token)
        .json(json!({ "verifyEmail": true }))
        .await
        .assert_status(204);

    let body = app.get("/admin/realms/acme").token(&token).await.json();
    assert_eq!(body["accessTokenLifespan"], 900);
    assert_eq!(body["displayName"], "Acme");
    assert_eq!(body["verifyEmail"], true);

    Ok(())
}

#[laravel::test]
async fn a_rename_moves_the_realm_to_the_new_name(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;

    app.put("/admin/realms/acme")
        .token(&token)
        .json(json!({ "realm": "acme2" }))
        .await
        .assert_status(204);

    app.get("/admin/realms/acme2").token(&token).await.assert_status(200);
    app.get("/admin/realms/acme").token(&token).await.assert_status(404);

    Ok(())
}

#[laravel::test]
async fn a_rename_to_a_used_name_is_a_conflict(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;
    realm_row("other").await?;

    app.put("/admin/realms/acme")
        .token(&token)
        .json(json!({ "realm": "other" }))
        .await
        .assert_status(409);

    app.get("/admin/realms/acme").token(&token).await.assert_status(200);
    app.get("/admin/realms/other").token(&token).await.assert_status(200);

    Ok(())
}

#[laravel::test]
async fn updating_an_unknown_realm_is_a_404(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;

    app.put("/admin/realms/nope")
        .token(&token)
        .json(json!({ "enabled": true }))
        .await
        .assert_status(404);

    Ok(())
}

#[laravel::test]
async fn master_cannot_be_renamed_or_deleted(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;

    let response = app
        .put("/admin/realms/master")
        .token(&token)
        .json(json!({ "realm": "x" }))
        .await;
    response.assert_status(400);
    assert!(response.json()["errorMessage"].is_string());

    app.get("/admin/whoami").token(&token).await.assert_status(200);
    app.get("/admin/realms/master").token(&token).await.assert_status(200);

    Ok(())
}

#[laravel::test]
async fn invalid_update_bodies_are_rejected(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;

    for body in [json!([]), json!({ "enabled": "yes" }), json!({ "realm": "a/b" })] {
        app.put("/admin/realms/acme")
            .token(&token)
            .json(body)
            .await
            .assert_status(400);
    }
    app.put("/admin/realms/acme")
        .token(&token)
        .body("not json")
        .await
        .assert_status(400);

    let body = app.get("/admin/realms/acme").token(&token).await.json();
    assert_eq!(body["enabled"], true);
    assert_eq!(body["realm"], "acme");

    Ok(())
}

#[laravel::test]
async fn nested_collections_are_ignored_on_update(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;

    app.put("/admin/realms/acme")
        .token(&token)
        .json(json!({ "users": [{ "username": "x" }], "roles": { "realm": [{ "name": "r" }] } }))
        .await
        .assert_status(204);

    assert_eq!(UserEntity::query().count().await?, 1);

    Ok(())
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

async fn populate(name: &str) -> laravel::Result<Realm> {
    let realm = realm_row(name).await?;
    let id = |kind: &str| format!("{kind}-{name}");

    attribute(&realm, "displayName", name).await?;
    create_signing_key(&realm.id).await?;
    create!(Client {
        id: id("client"),
        client_id: "web",
        realm_id: realm.id.clone(),
        enabled: true,
        protocol: "openid-connect",
    })
    .await?;
    db::table("client_attributes")
        .insert(values! { client_id: id("client"), name: "k", value: "v" })
        .await?;
    let role = create!(KeycloakRole {
        id: id("role"),
        name: "member",
        realm_id: realm.id.clone(),
        realm: realm.id.clone()
    })
    .await?;
    let user = create!(UserEntity {
        id: id("user"),
        username: "jo",
        realm_id: realm.id.clone(),
        enabled: true
    })
    .await?;
    set_password(&user.id, "secret").await?;
    create!(UserRoleMapping {
        role_id: role.id.clone(),
        user_id: user.id.clone()
    })
    .await?;
    create!(KeycloakGroup {
        id: id("group"),
        name: "staff",
        parent_group: " ",
        realm_id: realm.id.clone()
    })
    .await?;
    create!(UserSession {
        id: id("session"),
        realm_id: realm.id.clone(),
        user_id: user.id.clone()
    })
    .await?;
    create!(ClientSession {
        id: id("client-session"),
        client_id: id("client"),
        session_id: id("session"),
        realm_id: realm.id.clone()
    })
    .await?;
    db::table("offline_user_session")
        .insert(values! {
            user_session_id: id("offline"), user_id: user.id.clone(), realm_id: realm.id.clone(),
            created_on: 1, offline_flag: "1", last_session_refresh: 1
        })
        .await?;
    db::table("offline_client_session")
        .insert(values! {
            user_session_id: id("offline"), client_id: id("client"), offline_flag: "1",
            client_storage_provider: "local", external_client_id: "local"
        })
        .await?;

    db::table("authenticator_config")
        .insert(values! { id: id("auth-config"), alias: "a", realm_id: realm.id.clone() })
        .await?;
    db::table("authenticator_config_entry")
        .insert(values! { authenticator_id: id("auth-config"), name: "secret", value: "s" })
        .await?;
    db::table("required_action_provider")
        .insert(values! { id: id("action"), alias: "a", realm_id: realm.id.clone() })
        .await?;
    db::table("required_action_config")
        .insert(values! { required_action_id: id("action"), name: "k", value: "v" })
        .await?;
    db::table("client_auth_flow_bindings")
        .insert(values! { client_id: id("client"), binding_name: "browser_flow" })
        .await?;
    db::table("client_scope")
        .insert(values! { id: id("scope"), name: "profile", realm_id: realm.id.clone() })
        .await?;
    db::table("client_scope_client")
        .insert(values! { client_id: id("client"), scope_id: id("scope"), default_scope: true })
        .await?;
    db::table("resource_server")
        .insert(values! { id: id("client"), policy_enforce_mode: 0 })
        .await?;
    db::table("resource_server_scope")
        .insert(values! { id: id("rs-scope"), name: "read", resource_server_id: id("client") })
        .await?;

    Ok(realm)
}

#[laravel::test]
async fn deleting_a_realm_requires_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.delete("/admin/realms/master").await.assert_status(401);

    Ok(())
}

#[laravel::test]
async fn deleting_a_realm_removes_everything_that_belongs_to_it(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let before = snapshot().await?;
    populate("acme").await?;
    assert_ne!(snapshot().await?, before);

    app.delete("/admin/realms/acme").token(&token).await.assert_status(204);

    assert_eq!(snapshot().await?, before);
    app.get("/admin/realms/acme").token(&token).await.assert_status(404);

    Ok(())
}

#[laravel::test]
async fn deleting_a_realm_leaves_other_realms_alone(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    populate("other").await?;
    let before = snapshot().await?;
    populate("acme").await?;

    app.delete("/admin/realms/acme").token(&token).await.assert_status(204);

    assert_eq!(snapshot().await?, before);
    app.get("/admin/realms/other").token(&token).await.assert_status(200);

    Ok(())
}

#[laravel::test]
async fn deleting_an_unknown_realm_is_a_404(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;

    app.delete("/admin/realms/nope").token(&token).await.assert_status(404);

    Ok(())
}

#[laravel::test]
async fn master_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;

    let response = app.delete("/admin/realms/master").token(&token).await;
    response.assert_status(400);
    assert!(response.json()["errorMessage"].is_string());

    app.get("/admin/whoami").token(&token).await.assert_status(200);

    Ok(())
}

async fn count_where(table: &str, column: &str, value: &str) -> laravel::Result<u64> {
    db::table(table).filter(db::col(column).eq(value)).count().await
}

#[laravel::test]
async fn logout_all_and_session_removal_require_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.post("/admin/realms/master/logout-all").await.assert_status(401);
    app.delete("/admin/realms/master/sessions/x").await.assert_status(401);

    Ok(())
}

#[laravel::test]
async fn logout_all_removes_every_session_of_the_realm(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = populate("acme").await?;
    let other = populate("other").await?;

    let response = app.post("/admin/realms/acme/logout-all").token(&token).await;
    response.assert_status(200);
    response.assert_json(json!({}));

    for table in ["user_session", "offline_user_session", "client_session"] {
        assert_eq!(count_where(table, "realm_id", &acme.id).await?, 0, "{table} of acme");
        assert_eq!(count_where(table, "realm_id", &other.id).await?, 1, "{table} of other");
    }
    assert_eq!(
        count_where("offline_client_session", "user_session_id", "offline-acme").await?,
        0
    );
    assert_eq!(
        count_where("offline_client_session", "user_session_id", "offline-other").await?,
        1
    );
    app.get("/admin/realms/acme").token(&token).await.assert_status(200);

    Ok(())
}

#[laravel::test]
async fn logout_all_on_an_unknown_realm_is_a_404(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;

    app.post("/admin/realms/nope/logout-all")
        .token(&token)
        .await
        .assert_status(404);

    Ok(())
}

#[laravel::test]
async fn an_admin_removes_one_session(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = populate("acme").await?;
    create!(UserSession {
        id: "second",
        realm_id: acme.id.clone(),
        user_id: "user-acme"
    })
    .await?;

    app.delete("/admin/realms/acme/sessions/second")
        .token(&token)
        .await
        .assert_status(204);

    assert_eq!(count_where("user_session", "id", "second").await?, 0);
    assert_eq!(count_where("user_session", "id", "session-acme").await?, 1);

    Ok(())
}

#[laravel::test]
async fn an_offline_session_needs_is_offline(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    populate("acme").await?;

    app.delete("/admin/realms/acme/sessions/offline-acme")
        .token(&token)
        .await
        .assert_status(404);
    app.delete("/admin/realms/acme/sessions/offline-acme?isOffline=true")
        .token(&token)
        .await
        .assert_status(204);

    assert_eq!(
        count_where("offline_user_session", "user_session_id", "offline-acme").await?,
        0
    );
    assert_eq!(
        count_where("offline_client_session", "user_session_id", "offline-acme").await?,
        0
    );
    assert_eq!(count_where("user_session", "id", "session-acme").await?, 1);

    Ok(())
}

#[laravel::test]
async fn an_unknown_session_is_a_404(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;

    app.delete("/admin/realms/acme/sessions/nope")
        .token(&token)
        .await
        .assert_status(404);
    app.delete("/admin/realms/nope/sessions/x")
        .token(&token)
        .await
        .assert_status(404);

    Ok(())
}

#[laravel::test]
async fn a_session_of_another_realm_is_not_removed(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    populate("acme").await?;
    populate("other").await?;

    app.delete("/admin/realms/acme/sessions/session-other")
        .token(&token)
        .await
        .assert_status(404);
    app.delete("/admin/realms/acme/sessions/offline-other?isOffline=true")
        .token(&token)
        .await
        .assert_status(404);

    assert_eq!(count_where("user_session", "id", "session-other").await?, 1);
    assert_eq!(
        count_where("offline_user_session", "user_session_id", "offline-other").await?,
        1
    );

    Ok(())
}

#[laravel::test]
async fn master_cannot_be_disabled(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;

    app.put("/admin/realms/master")
        .token(&token)
        .json(json!({ "enabled": false }))
        .await
        .assert_status(400);

    app.get("/admin/whoami").token(&token).await.assert_status(200);
    app.put("/admin/realms/master")
        .token(&token)
        .json(json!({ "enabled": true }))
        .await
        .assert_status(204);

    Ok(())
}

#[laravel::test]
async fn names_and_values_the_database_cannot_hold_are_rejected(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let long = "a".repeat(256);

    for body in [
        json!({ "realm": long }),
        json!({ "realm": "a\nb" }),
        json!({ "realm": "a\u{0}b" }),
        json!({ "realm": "." }),
        json!({ "realm": ".." }),
        json!({ "realm": "ok", "loginTheme": long }),
        json!({ "realm": "ok", "otpPolicyType": "t".repeat(37) }),
        json!({ "realm": "ok", "displayName": "a\u{0}b" }),
        json!({ "realm": "ok", "attributes": { long.clone(): "v" } }),
    ] {
        let response = app.post("/admin/realms").token(&token).json(body.clone()).await;
        response.assert_status(400);
        assert!(response.json()["errorMessage"].is_string(), "no message for {body}");
    }

    assert_eq!(Realm::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn the_location_header_escapes_the_name(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;

    app.post("/admin/realms")
        .token(&token)
        .json(json!({ "realm": "my realm?é" }))
        .await
        .assert_status(201)
        .assert_header(
            "Location",
            &format!("{}/admin/realms/my%20realm%3F%C3%A9", laravel::config().app.url),
        );

    Ok(())
}

#[laravel::test]
async fn a_free_form_attribute_can_be_removed_with_null(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;
    app.put("/admin/realms/acme")
        .token(&token)
        .json(json!({ "attributes": { "k": "v", "keep": "x" } }))
        .await
        .assert_status(204);

    app.put("/admin/realms/acme")
        .token(&token)
        .json(json!({ "attributes": { "k": null } }))
        .await
        .assert_status(204);

    let body = app.get("/admin/realms/acme").token(&token).await.json();
    assert!(body["attributes"].get("k").is_none());
    assert_eq!(body["attributes"]["keep"], "x");

    Ok(())
}
