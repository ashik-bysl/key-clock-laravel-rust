use app::actions::auth::seed::seed_admin;
use app::models::{ClientScope, Realm};
use laravel::db::{self, col, values};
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

    let long = "x".repeat(4000);

    for id in ["s9", "missing", "%00", long.as_str()] {
        for family in ["client-scopes", "client-templates"] {
            let path = format!("/admin/realms/acme/{family}/{id}");
            app.put(path.clone())
                .token(&token)
                .json(json!({"name": "changed"}))
                .await
                .assert_status(404);
            app.delete(path).token(&token).await.assert_status(404);
        }
    }

    let outsider = ClientScope::first_where(ClientScope::id.eq("s9"))
        .await?
        .expect("still there");
    assert_eq!(outsider.name.as_deref(), Some("outsider"));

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

async fn scope_names(realm_id: &str) -> laravel::Result<Vec<String>> {
    let mut names: Vec<String> = db::table("client_scope")
        .filter(db::col("realm_id").eq(realm_id))
        .pluck("name")
        .await?;
    names.sort();

    Ok(names)
}

#[laravel::test]
async fn an_admin_creates_a_client_scope(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;

    let response = app
        .post("/admin/realms/acme/client-scopes")
        .token(&token)
        .json(json!({
            "name": "  profile ",
            "description": "Basic profile",
            "attributes": {"include.in.token.scope": true, "gui.order": 3, "consent.screen.text": "Profile"},
            "protocolMappers": [{"name": "ignored"}],
            "unknown": 1
        }))
        .await;
    response.assert_status(201);
    assert!(response.text().is_empty());

    let location = response.header("Location").expect("a Location header").to_string();
    let id = location.rsplit('/').next().expect("an id in the Location").to_string();
    assert!(location.ends_with(&format!("/admin/realms/acme/client-scopes/{id}")));

    let scope = app
        .get(format!("/admin/realms/acme/client-scopes/{id}"))
        .token(&token)
        .await
        .json();
    assert_eq!(scope["name"], "profile");
    assert_eq!(scope["description"], "Basic profile");
    assert_eq!(scope["protocol"], "openid-connect");
    assert_eq!(scope["attributes"]["include.in.token.scope"], "true");
    assert_eq!(scope["attributes"]["gui.order"], "3");
    assert!(scope.get("protocolMappers").is_none());

    let saml = app
        .post("/admin/realms/acme/client-templates")
        .token(&token)
        .json(json!({"name": "saml-one", "protocol": "saml", "id": "chosen-id"}))
        .await;
    saml.assert_status(201);
    let chosen = app
        .get("/admin/realms/acme/client-scopes/chosen-id")
        .token(&token)
        .await;
    chosen.assert_status(200);
    assert_eq!(chosen.json()["protocol"], "saml");

    Ok(())
}

#[laravel::test]
async fn names_are_unique_per_realm(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    scope_row(&acme, "s1", "profile").await?;
    scope_row(&other, "s2", "email").await?;

    let taken = app
        .post("/admin/realms/acme/client-scopes")
        .token(&token)
        .json(json!({"name": "profile"}))
        .await;
    taken.assert_status(409);
    assert_eq!(taken.json()["errorMessage"], "Client scope already exists.");

    app.post("/admin/realms/acme/client-scopes")
        .token(&token)
        .json(json!({"name": " profile "}))
        .await
        .assert_status(409);
    app.post("/admin/realms/acme/client-scopes")
        .token(&token)
        .json(json!({"name": "Profile"}))
        .await
        .assert_status(201);
    app.post("/admin/realms/acme/client-scopes")
        .token(&token)
        .json(json!({"name": "email"}))
        .await
        .assert_status(201);
    app.post("/admin/realms/acme/client-scopes")
        .token(&token)
        .json(json!({"name": "ünï cödé with spaces"}))
        .await
        .assert_status(201);

    let used = app
        .post("/admin/realms/acme/client-scopes")
        .token(&token)
        .json(json!({"name": "another", "id": "s1"}))
        .await;
    used.assert_status(409);
    assert_eq!(scope_names("realm-acme").await?.len(), 4);

    Ok(())
}

#[laravel::test]
async fn invalid_scopes_are_400(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;
    let long = "x".repeat(256);
    let many: serde_json::Map<String, serde_json::Value> = (0..201).map(|n| (format!("a{n}"), json!("v"))).collect();

    for body in [
        json!([]),
        json!("scope"),
        json!({}),
        json!({"name": null}),
        json!({"name": ""}),
        json!({"name": "   "}),
        json!({"name": 5}),
        json!({"name": long}),
        json!({"name": "bad\u{0}name"}),
        json!({"name": "bad\nname"}),
        json!({"name": "ok", "protocol": "ldap"}),
        json!({"name": "ok", "protocol": 5}),
        json!({"name": "ok", "description": long}),
        json!({"name": "ok", "description": 5}),
        json!({"name": "ok", "description": "a\u{0}"}),
        json!({"name": "ok", "attributes": []}),
        json!({"name": "ok", "attributes": {"": "v"}}),
        json!({"name": "ok", "attributes": {"a": null}}),
        json!({"name": "ok", "attributes": {"a": ["x"]}}),
        json!({"name": "ok", "attributes": {"a": "x".repeat(2049)}}),
        json!({"name": "ok", "attributes": {"a\u{0}": "v"}}),
        json!({"name": "ok", "attributes": many}),
        json!({"name": "ok", "id": 5}),
        json!({"name": "ok", "id": ""}),
        json!({"name": "ok", "id": "x".repeat(37)}),
        json!({"name": "ok", "id": "a\u{0}"}),
    ] {
        let response = app
            .post("/admin/realms/acme/client-scopes")
            .token(&token)
            .json(body.clone())
            .await;
        assert_eq!(response.status(), 400, "{body}");
    }

    app.post("/admin/realms/acme/client-scopes")
        .token(&token)
        .body("{")
        .await
        .assert_status(400);
    app.post("/admin/realms/acme/client-scopes")
        .token(&token)
        .await
        .assert_status(400);
    app.post("/admin/realms/missing/client-scopes")
        .token(&token)
        .json(json!({"name": "ok"}))
        .await
        .assert_status(404);
    assert!(scope_names("realm-acme").await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn an_admin_updates_a_client_scope(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    scope_row(&acme, "s1", "profile").await?;

    app.put("/admin/realms/acme/client-scopes/s1")
        .token(&token)
        .json(json!({"name": " renamed ", "description": "About me", "protocol": "saml", "id": "ignored"}))
        .await
        .assert_status(204);

    let shown = app.get("/admin/realms/acme/client-scopes/s1").token(&token).await;
    shown.assert_status(200);
    let body = shown.json();
    assert_eq!(body["id"], "s1");
    assert_eq!(body["name"], "renamed");
    assert_eq!(body["description"], "About me");
    assert_eq!(body["protocol"], "saml");

    app.put("/admin/realms/acme/client-templates/s1")
        .token(&token)
        .json(json!({"protocol": "openid-connect"}))
        .await
        .assert_status(204);
    let body = app
        .get("/admin/realms/acme/client-scopes/s1")
        .token(&token)
        .await
        .json();
    assert_eq!(body["name"], "renamed");
    assert_eq!(body["description"], "About me");
    assert_eq!(body["protocol"], "openid-connect");

    app.put("/admin/realms/acme/client-scopes/s1")
        .token(&token)
        .json(json!({"description": ""}))
        .await
        .assert_status(204);
    let body = app
        .get("/admin/realms/acme/client-scopes/s1")
        .token(&token)
        .await
        .json();
    assert!(body.get("description").is_none());

    app.put("/admin/realms/acme/client-scopes/missing")
        .token(&token)
        .json(json!({"name": "x"}))
        .await
        .assert_status(404);
    let unknown = app
        .put("/admin/realms/acme/client-scopes/missing")
        .token(&token)
        .json(json!({"name": "x"}))
        .await;
    assert_eq!(unknown.json()["errorMessage"], "Client scope not found.");
    let no_realm = app
        .put("/admin/realms/missing/client-scopes/s1")
        .token(&token)
        .json(json!({"name": "x"}))
        .await;
    no_realm.assert_status(404);
    assert_eq!(no_realm.json()["errorMessage"], "Realm not found.");

    app.put("/admin/realms/acme/client-scopes/s1")
        .json(json!({"name": "x"}))
        .await
        .assert_status(401);

    Ok(())
}

#[laravel::test]
async fn attributes_are_replaced_as_a_whole(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    scope_row(&acme, "s1", "profile").await?;
    scope_attribute("s1", "a", "1").await?;
    scope_attribute("s1", "b", "2").await?;

    app.put("/admin/realms/acme/client-scopes/s1")
        .token(&token)
        .json(json!({"name": "profile"}))
        .await
        .assert_status(204);
    let body = app
        .get("/admin/realms/acme/client-scopes/s1")
        .token(&token)
        .await
        .json();
    assert_eq!(body["attributes"], json!({"a": "1", "b": "2"}));

    app.put("/admin/realms/acme/client-scopes/s1")
        .token(&token)
        .json(json!({"attributes": {"c": 3, "d": true}}))
        .await
        .assert_status(204);
    let body = app
        .get("/admin/realms/acme/client-scopes/s1")
        .token(&token)
        .await
        .json();
    assert_eq!(body["attributes"], json!({"c": "3", "d": "true"}));

    app.put("/admin/realms/acme/client-scopes/s1")
        .token(&token)
        .json(json!({"attributes": {}}))
        .await
        .assert_status(204);
    let body = app
        .get("/admin/realms/acme/client-scopes/s1")
        .token(&token)
        .await
        .json();
    assert_eq!(body["attributes"], json!({}));

    Ok(())
}

#[laravel::test]
async fn names_are_unique_per_realm_on_rename(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    scope_row(&acme, "s1", "profile").await?;
    scope_row(&acme, "s2", "email").await?;
    scope_row(&other, "s3", "roles").await?;

    let taken = app
        .put("/admin/realms/acme/client-scopes/s2")
        .token(&token)
        .json(json!({"name": " profile "}))
        .await;
    taken.assert_status(409);
    assert_eq!(taken.json()["errorMessage"], "Client scope already exists.");

    for name in ["email", "roles", "Profile"] {
        app.put("/admin/realms/acme/client-scopes/s2")
            .token(&token)
            .json(json!({"name": name}))
            .await
            .assert_status(204);
    }

    assert_eq!(scope_names("realm-acme").await?.len(), 2);
    app.put("/admin/realms/acme/client-scopes/s3")
        .token(&token)
        .json(json!({"name": "x"}))
        .await
        .assert_status(404);

    Ok(())
}

#[laravel::test]
async fn invalid_scopes_are_400_on_update(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    scope_row(&acme, "s1", "profile").await?;
    scope_attribute("s1", "a", "1").await?;
    let long = "x".repeat(256);
    let many: serde_json::Map<String, serde_json::Value> = (0..201).map(|n| (format!("a{n}"), json!("v"))).collect();

    for body in [
        json!([]),
        json!("scope"),
        json!({"name": ""}),
        json!({"name": "   "}),
        json!({"name": 5}),
        json!({"name": long}),
        json!({"name": "bad\u{0}name"}),
        json!({"protocol": "ldap"}),
        json!({"protocol": 5}),
        json!({"description": long}),
        json!({"description": 5}),
        json!({"description": "a\u{0}"}),
        json!({"attributes": []}),
        json!({"attributes": {"": "v"}}),
        json!({"attributes": {"a": null}}),
        json!({"attributes": {"a": {"x": 1}}}),
        json!({"attributes": {"a": "x".repeat(2049)}}),
        json!({"attributes": many}),
    ] {
        let response = app
            .put("/admin/realms/acme/client-scopes/s1")
            .token(&token)
            .json(body.clone())
            .await;
        assert_eq!(response.status(), 400, "{body}");
    }

    app.put("/admin/realms/acme/client-scopes/s1")
        .token(&token)
        .body("{")
        .await
        .assert_status(400);

    let body = app
        .get("/admin/realms/acme/client-scopes/s1")
        .token(&token)
        .await
        .json();
    assert_eq!(body["name"], "profile");
    assert_eq!(body["attributes"], json!({"a": "1"}));

    Ok(())
}

#[laravel::test]
async fn an_admin_deletes_a_client_scope(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    scope_row(&acme, "s1", "profile").await?;
    scope_row(&acme, "s2", "email").await?;
    scope_row(&acme, "s3", "roles").await?;

    app.delete("/admin/realms/acme/client-scopes/s1")
        .token(&token)
        .await
        .assert_status(204);
    app.get("/admin/realms/acme/client-scopes/s1")
        .token(&token)
        .await
        .assert_status(404);
    let again = app.delete("/admin/realms/acme/client-scopes/s1").token(&token).await;
    again.assert_status(404);
    assert_eq!(again.json()["errorMessage"], "Client scope not found.");

    app.delete("/admin/realms/acme/client-templates/s2")
        .token(&token)
        .await
        .assert_status(204);
    app.get("/admin/realms/acme/client-scopes/s2")
        .token(&token)
        .await
        .assert_status(404);

    let no_realm = app.delete("/admin/realms/missing/client-scopes/s3").token(&token).await;
    no_realm.assert_status(404);
    assert_eq!(no_realm.json()["errorMessage"], "Realm not found.");
    app.delete("/admin/realms/acme/client-scopes/s3")
        .await
        .assert_status(401);

    assert_eq!(scope_names("realm-acme").await?, ["roles"]);

    Ok(())
}

async fn rows_of(table: &str, column: &str, scope: &str) -> laravel::Result<u64> {
    db::table(table).filter(col(column).eq(scope)).count().await
}

const SCOPE_TABLES: [(&str, &str); 8] = [
    ("client_scope", "id"),
    ("client_scope_attributes", "scope_id"),
    ("protocol_mapper", "client_scope_id"),
    ("client_scope_role_mapping", "scope_id"),
    ("client_scope_client", "scope_id"),
    ("default_client_scope", "scope_id"),
    ("user_consent_client_scope", "scope_id"),
    ("fed_user_consent_cl_scope", "scope_id"),
];

async fn scope_with_rows(realm: &Realm, id: &str, name: &str) -> laravel::Result<()> {
    scope_row(realm, id, name).await?;
    scope_attribute(id, "a", "1").await?;
    mapper(id, &format!("{id}-m"), "mapper").await?;
    db::table("protocol_mapper_config")
        .insert(values! { protocol_mapper_id: format!("{id}-m"), name: "k", value: "v" })
        .await?;
    db::table("client_scope_role_mapping")
        .insert(values! { scope_id: id, role_id: "r1" })
        .await?;
    db::table("client_scope_client")
        .insert(values! { client_id: "c1", scope_id: id, default_scope: true })
        .await?;
    db::table("default_client_scope")
        .insert(values! { realm_id: realm.id.clone(), scope_id: id, default_scope: true })
        .await?;
    db::table("user_consent_client_scope")
        .insert(values! { user_consent_id: "uc1", scope_id: id })
        .await?;
    db::table("fed_user_consent_cl_scope")
        .insert(values! { user_consent_id: "fc1", scope_id: id })
        .await?;

    Ok(())
}

#[laravel::test]
async fn deleting_a_scope_removes_its_rows(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    db::query!("SET CONSTRAINTS ALL DEFERRED").statement().await?;
    scope_with_rows(&acme, "s1", "profile").await?;
    scope_with_rows(&acme, "s2", "email").await?;

    for (table, column) in SCOPE_TABLES {
        assert_eq!(rows_of(table, column, "s1").await?, 1, "{table} before");
    }

    app.delete("/admin/realms/acme/client-scopes/s1")
        .token(&token)
        .await
        .assert_status(204);

    for (table, column) in SCOPE_TABLES {
        assert_eq!(rows_of(table, column, "s1").await?, 0, "{table} of the deleted scope");
        assert_eq!(rows_of(table, column, "s2").await?, 1, "{table} of the other scope");
    }
    assert_eq!(
        rows_of("protocol_mapper_config", "protocol_mapper_id", "s1-m").await?,
        0
    );
    assert_eq!(
        rows_of("protocol_mapper_config", "protocol_mapper_id", "s2-m").await?,
        1
    );

    Ok(())
}

#[laravel::test]
async fn the_location_of_a_created_scope_is_percent_encoded(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;

    for (id, encoded) in [
        ("é-ü", "%C3%A9-%C3%BC"),
        ("a/b", "a%2Fb"),
        ("a b", "a%20b"),
        ("a%2Fb", "a%252Fb"),
    ] {
        let response = app
            .post("/admin/realms/acme/client-scopes")
            .token(&token)
            .json(json!({"name": format!("scope {id}"), "id": id}))
            .await;
        response.assert_status(201);
        let location = response.header("Location").expect("a location");
        assert!(
            location.ends_with(&format!("/admin/realms/acme/client-scopes/{encoded}")),
            "{location}"
        );

        let path = location
            .split_once("/admin/realms")
            .map(|(_, rest)| format!("/admin/realms{rest}"))
            .expect("a path");
        let shown = app.get(path).token(&token).await;
        shown.assert_status(200);
        assert_eq!(shown.json()["id"], id);
    }

    Ok(())
}
