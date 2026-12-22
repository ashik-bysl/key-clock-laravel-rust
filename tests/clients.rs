use app::actions::auth::keys::create_signing_key;
use app::actions::auth::password::set_password;
use app::actions::auth::seed::seed_admin;
use app::models::{Client, ClientSession, KeycloakRole, Realm, UserEntity, UserSession};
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
        protocol: "openid-connect",
    })
    .await
}

fn client_path(realm: &str, id: &str) -> String {
    format!("/admin/realms/{realm}/clients/{id}")
}

#[laravel::test]
async fn reading_a_client_requires_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.get("/admin/realms/master/clients/x").await.assert_status(401);

    Ok(())
}

#[laravel::test]
async fn an_admin_gets_a_client(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    create!(Client {
        id: "c1",
        client_id: "web",
        realm_id: acme.id.clone(),
        name: "Web app",
        description: "The site",
        root_url: "https://root.example",
        base_url: "/app",
        management_url: "https://admin.example",
        enabled: true,
        standard_flow_enabled: true,
        public_client: true,
        full_scope_allowed: true,
        registration_token: "never-shown",
        protocol: "openid-connect",
    })
    .await?;
    db::table("redirect_uris")
        .insert(values! { client_id: "c1", value: "https://a.example/*" })
        .await?;
    db::table("web_origins")
        .insert(values! { client_id: "c1", value: "https://a.example" })
        .await?;
    db::table("client_attributes")
        .insert(values! { client_id: "c1", name: "pkce", value: "S256" })
        .await?;

    let response = app.get(client_path("acme", "c1")).token(&token).await;
    response.assert_status(200);
    let body = response.json();

    assert_eq!(body["id"], "c1");
    assert_eq!(body["clientId"], "web");
    assert_eq!(body["name"], "Web app");
    assert_eq!(body["description"], "The site");
    assert_eq!(body["rootUrl"], "https://root.example");
    assert_eq!(body["baseUrl"], "/app");
    assert_eq!(body["adminUrl"], "https://admin.example");
    assert_eq!(body["enabled"], true);
    assert_eq!(body["publicClient"], true);
    assert_eq!(body["standardFlowEnabled"], true);
    assert_eq!(body["implicitFlowEnabled"], false);
    assert_eq!(body["bearerOnly"], false);
    assert_eq!(body["protocol"], "openid-connect");
    assert_eq!(body["redirectUris"], json!(["https://a.example/*"]));
    assert_eq!(body["webOrigins"], json!(["https://a.example"]));
    assert_eq!(body["attributes"], json!({ "pkce": "S256" }));
    assert!(body.get("registrationToken").is_none());
    assert!(!response.text().contains("never-shown"));

    Ok(())
}

#[laravel::test]
async fn an_unknown_client_or_realm_is_a_404(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1", "web").await?;

    let response = app.get(client_path("acme", "nope")).token(&token).await;
    response.assert_status(404);
    assert_eq!(response.json()["errorMessage"], "Client not found.");

    let response = app.get(client_path("nope", "c1")).token(&token).await;
    response.assert_status(404);
    assert_eq!(response.json()["errorMessage"], "Realm not found.");

    app.get(client_path("acme", "a%00b"))
        .token(&token)
        .await
        .assert_status(404);

    Ok(())
}

#[laravel::test]
async fn a_client_of_another_realm_is_not_reachable(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;
    let other = realm_row("other").await?;
    client_row(&other, "c1", "web").await?;

    app.get(client_path("acme", "c1"))
        .token(&token)
        .await
        .assert_status(404);
    app.get(client_path("other", "c1"))
        .token(&token)
        .await
        .assert_status(200);

    Ok(())
}

#[laravel::test]
async fn secrets_follow_the_client_type(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    create!(Client {
        id: "pub",
        client_id: "pub",
        realm_id: acme.id.clone(),
        public_client: true,
        secret: "leftover",
    })
    .await?;
    create!(Client {
        id: "conf",
        client_id: "conf",
        realm_id: acme.id.clone(),
        secret: "s3cret",
    })
    .await?;

    let public = app.get(client_path("acme", "pub")).token(&token).await.json();
    assert!(public.get("secret").is_none());

    let confidential = app.get(client_path("acme", "conf")).token(&token).await.json();
    assert_eq!(confidential["secret"], "s3cret");

    Ok(())
}

async fn client_ids(app: &Application, token: &str, path: &str) -> Vec<String> {
    let response = app.get(path).token(token).await;
    response.assert_status(200);

    response
        .json()
        .as_array()
        .expect("an array")
        .iter()
        .map(|client| client["clientId"].as_str().expect("a client id").to_string())
        .collect()
}

#[laravel::test]
async fn listing_clients_requires_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.get("/admin/realms/master/clients").await.assert_status(401);

    Ok(())
}

#[laravel::test]
async fn an_admin_lists_the_clients_of_a_realm(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    client_row(&acme, "c2", "zed").await?;
    client_row(&acme, "c1", "amy").await?;
    client_row(&other, "c3", "intruder").await?;
    db::table("redirect_uris")
        .insert(values! { client_id: "c1", value: "https://a.example/*" })
        .await?;

    let response = app.get("/admin/realms/acme/clients").token(&token).await;
    response.assert_status(200);

    assert_eq!(
        client_ids(&app, &token, "/admin/realms/acme/clients").await,
        ["amy", "zed"]
    );
    assert_eq!(response.json()[0]["redirectUris"], json!(["https://a.example/*"]));

    app.get("/admin/realms/nope/clients")
        .token(&token)
        .await
        .assert_status(404);
    assert!(
        client_ids(&app, &token, "/admin/realms/other/clients?clientId=none")
            .await
            .is_empty()
    );

    Ok(())
}

#[laravel::test]
async fn client_id_filter_is_exact_unless_search_is_true(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1", "web").await?;
    client_row(&acme, "c2", "Web-admin").await?;
    client_row(&acme, "c3", "mobile").await?;
    let list = |query: &str| format!("/admin/realms/acme/clients?{query}");

    assert_eq!(client_ids(&app, &token, &list("clientId=web")).await, ["web"]);
    assert_eq!(
        client_ids(&app, &token, &list("clientId=web&search=false")).await,
        ["web"]
    );
    let mut found = client_ids(&app, &token, &list("clientId=web&search=true")).await;
    found.sort();
    assert_eq!(found, ["Web-admin", "web"]);
    assert_eq!(
        client_ids(&app, &token, &list("clientId=ob&search=true")).await,
        ["mobile"]
    );

    Ok(())
}

#[laravel::test]
async fn q_matches_attributes(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    for (id, name) in [("c1", "a"), ("c2", "b"), ("c3", "c")] {
        client_row(&acme, id, name).await?;
    }
    for (id, key, value) in [
        ("c1", "team", "red"),
        ("c1", "tier", "gold"),
        ("c2", "team", "red"),
        ("c3", "team", "blue"),
    ] {
        db::table("client_attributes")
            .insert(values! { client_id: id, name: key, value: value })
            .await?;
    }
    let list = |query: &str| format!("/admin/realms/acme/clients?{query}");

    assert_eq!(client_ids(&app, &token, &list("q=team:red")).await, ["a", "b"]);
    assert_eq!(client_ids(&app, &token, &list("q=team:red%20tier:gold")).await, ["a"]);
    assert!(client_ids(&app, &token, &list("q=team:re")).await.is_empty());
    for bad in ["q=novalue", "q=:x"] {
        app.get(list(bad)).token(&token).await.assert_status(400);
    }

    Ok(())
}

#[laravel::test]
async fn filters_treat_wildcards_as_text(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    for name in ["a_b", "axb", "100%"] {
        client_row(&acme, &format!("id-{name}"), name).await?;
    }
    let list = |query: &str| format!("/admin/realms/acme/clients?{query}");

    assert_eq!(
        client_ids(&app, &token, &list("clientId=a_b&search=true")).await,
        ["a_b"]
    );
    assert_eq!(
        client_ids(&app, &token, &list("clientId=%25&search=true")).await,
        ["100%"]
    );
    assert!(
        client_ids(&app, &token, &list("clientId=%27%20OR%201%3D1%20--&search=true"))
            .await
            .is_empty()
    );
    for query in ["clientId=a%00b", "clientId=a%00b&search=true", "q=k:a%00b"] {
        app.get(list(query)).token(&token).await.assert_status(400);
    }

    Ok(())
}

#[laravel::test]
async fn paging_values_are_bounded(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    for name in ["a", "b", "c", "d", "e"] {
        client_row(&acme, &format!("id-{name}"), name).await?;
    }

    assert_eq!(
        client_ids(&app, &token, "/admin/realms/acme/clients?first=1&max=2").await,
        ["b", "c"]
    );
    assert_eq!(
        client_ids(&app, &token, "/admin/realms/acme/clients?first=4&max=10").await,
        ["e"]
    );
    for query in ["first=-1", "max=abc", "max=0", "max=-5", "max=999999", "first=999999"] {
        let found = client_ids(&app, &token, &format!("/admin/realms/acme/clients?{query}")).await;
        assert!(found.len() <= 5, "{query}");
    }

    Ok(())
}

#[laravel::test]
async fn viewable_only_changes_nothing_for_an_admin(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1", "a").await?;
    client_row(&acme, "c2", "b").await?;

    assert_eq!(
        client_ids(&app, &token, "/admin/realms/acme/clients?viewableOnly=true").await,
        ["a", "b"]
    );

    Ok(())
}

fn clients_path(realm: &str) -> String {
    format!("/admin/realms/{realm}/clients")
}

async fn created_id(app: &Application, token: &str, realm: &str, body: serde_json::Value) -> String {
    let response = app.post(clients_path(realm)).token(token).json(body).await;
    response.assert_status(201);

    response
        .header("Location")
        .expect("a Location header")
        .rsplit('/')
        .next()
        .expect("an id")
        .to_string()
}

#[laravel::test]
async fn creating_a_client_requires_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.post("/admin/realms/master/clients")
        .json(json!({ "clientId": "x" }))
        .await
        .assert_status(401);

    Ok(())
}

#[laravel::test]
async fn an_admin_creates_a_client(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;

    let response = app
        .post(clients_path("acme"))
        .token(&token)
        .json(json!({
            "clientId": " web ", "name": "Web", "rootUrl": "https://root.example", "adminUrl": "https://admin.example",
            "redirectUris": ["https://a.example/*", "https://a.example/*", "https://b.example/*"],
            "webOrigins": ["+"], "attributes": { "pkce": "S256", "n": 5, "flag": true },
            "protocolMappers": [{ "name": "ignored" }], "defaultClientScopes": ["ignored"], "id": "chosen"
        }))
        .await;
    response.assert_status(201);
    assert!(response.text().is_empty());

    let location = response.header("Location").expect("a Location header").to_string();
    let prefix = format!("{}/admin/realms/acme/clients/", laravel::config().app.url);
    assert!(location.starts_with(&prefix), "{location}");

    let id = location.trim_start_matches(&prefix);
    let body = app.get(client_path("acme", id)).token(&token).await.json();
    assert_eq!(body["clientId"], "web");
    assert_eq!(body["name"], "Web");
    assert_eq!(body["adminUrl"], "https://admin.example");
    assert_eq!(body["enabled"], true);
    assert_eq!(body["protocol"], "openid-connect");
    assert_eq!(body["publicClient"], false);
    assert_eq!(body["fullScopeAllowed"], true);
    assert_eq!(body["standardFlowEnabled"], true);
    assert_eq!(body["implicitFlowEnabled"], false);
    assert_eq!(body["clientAuthenticatorType"], "client-secret");
    assert_ne!(body["id"], "chosen");
    assert_eq!(
        body["redirectUris"],
        json!(["https://a.example/*", "https://b.example/*"])
    );
    assert_eq!(body["webOrigins"], json!(["+"]));
    assert_eq!(body["attributes"], json!({ "flag": "true", "n": "5", "pkce": "S256" }));
    assert_eq!(db::table("protocol_mapper").count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn client_ids_are_unique_per_realm(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;
    realm_row("other").await?;

    created_id(&app, &token, "acme", json!({ "clientId": "web" })).await;
    created_id(&app, &token, "acme", json!({ "clientId": "Web" })).await;
    created_id(&app, &token, "other", json!({ "clientId": "web" })).await;

    let response = app
        .post(clients_path("acme"))
        .token(&token)
        .json(json!({ "clientId": "web" }))
        .await;
    response.assert_status(409);
    assert!(response.json()["errorMessage"].is_string());
    assert_eq!(Client::query().filter(Client::client_id.eq("web")).count().await?, 2);

    Ok(())
}

#[laravel::test]
async fn secrets_follow_the_client_type_on_create(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;
    let get = |id: String| {
        let app = &app;
        let token = &token;
        async move { app.get(client_path("acme", &id)).token(token).await.json() }
    };

    let confidential = get(created_id(&app, &token, "acme", json!({ "clientId": "conf" })).await).await;
    let secret = confidential["secret"].as_str().expect("a generated secret");
    assert_eq!(secret.len(), 32);
    assert!(secret.chars().all(|c| c.is_ascii_alphanumeric()));

    let supplied = get(created_id(&app, &token, "acme", json!({ "clientId": "own", "secret": "mine" })).await).await;
    assert_eq!(supplied["secret"], "mine");

    for (name, extra) in [
        ("pub", json!({ "publicClient": true })),
        ("bearer", json!({ "bearerOnly": true })),
    ] {
        let mut body = json!({ "clientId": name, "secret": "ignored" });
        body.as_object_mut()
            .expect("an object")
            .extend(extra.as_object().expect("an object").clone());
        let client = get(created_id(&app, &token, "acme", body).await).await;
        assert!(client.get("secret").is_none(), "{name}");
    }
    assert_eq!(
        Client::query()
            .filter(Client::client_id.eq("pub"))
            .first()
            .await?
            .expect("a client")
            .secret,
        None
    );

    Ok(())
}

#[laravel::test]
async fn invalid_bodies_are_rejected(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;
    let long = "a".repeat(256);

    for body in [
        json!([]),
        json!({}),
        json!({ "clientId": "" }),
        json!({ "clientId": "   " }),
        json!({ "clientId": 5 }),
        json!({ "clientId": long }),
        json!({ "clientId": "a\u{0}b" }),
        json!({ "clientId": "a\nb" }),
        json!({ "clientId": "a", "enabled": "yes" }),
        json!({ "clientId": "a", "publicClient": 1 }),
        json!({ "clientId": "a", "name": long }),
        json!({ "clientId": "a", "name": "x\u{0}" }),
        json!({ "clientId": "a", "notBefore": "soon" }),
        json!({ "clientId": "a", "redirectUris": "https://x" }),
        json!({ "clientId": "a", "redirectUris": [5] }),
        json!({ "clientId": "a", "redirectUris": [""] }),
        json!({ "clientId": "a", "webOrigins": [long] }),
        json!({ "clientId": "a", "attributes": [] }),
        json!({ "clientId": "a", "attributes": { "k": { "x": 1 } } }),
        json!({ "clientId": "a", "attributes": { "k": null } }),
    ] {
        let response = app.post(clients_path("acme")).token(&token).json(body.clone()).await;
        response.assert_status(400);
        assert!(response.json()["errorMessage"].is_string(), "no message for {body}");
    }
    app.post(clients_path("acme"))
        .token(&token)
        .body("not json")
        .await
        .assert_status(400);
    assert_eq!(
        Client::query()
            .filter(Client::realm_id.eq("realm-acme"))
            .count()
            .await?,
        0
    );

    Ok(())
}

#[laravel::test]
async fn creating_a_client_in_an_unknown_realm_is_a_404(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;

    app.post(clients_path("nope"))
        .token(&token)
        .json(json!({ "clientId": "web" }))
        .await
        .assert_status(404);

    Ok(())
}

#[laravel::test]
async fn a_created_public_client_can_log_in(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    create_signing_key(&acme.id).await?;
    let user = create!(UserEntity {
        id: "u1",
        username: "jo",
        realm_id: acme.id.clone(),
        enabled: true,
        email_constraint: uuid::Uuid::new_v4().to_string()
    })
    .await?;
    set_password(&user.id, "secret").await?;

    created_id(
        &app,
        &token,
        "acme",
        json!({ "clientId": "web", "publicClient": true, "directAccessGrantsEnabled": true }),
    )
    .await;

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
async fn updating_a_client_requires_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.put("/admin/realms/master/clients/x")
        .json(json!({}))
        .await
        .assert_status(401);

    Ok(())
}

#[laravel::test]
async fn an_admin_updates_a_client(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    create!(Client {
        id: "c1",
        client_id: "web",
        realm_id: acme.id.clone(),
        name: "Old",
        description: "Keep me",
        root_url: "https://old.example",
        enabled: true,
        protocol: "openid-connect",
    })
    .await?;

    app.put(client_path("acme", "c1"))
        .token(&token)
        .json(json!({
            "clientId": " site ", "name": "New", "rootUrl": "", "enabled": false, "publicClient": true,
            "directAccessGrantsEnabled": true, "notBefore": 7, "id": "other-id", "protocolMappers": [{ "name": "x" }]
        }))
        .await
        .assert_status(204);

    let body = app.get(client_path("acme", "c1")).token(&token).await.json();
    assert_eq!(body["id"], "c1");
    assert_eq!(body["clientId"], "site");
    assert_eq!(body["name"], "New");
    assert_eq!(body["description"], "Keep me");
    assert!(body.get("rootUrl").is_none());
    assert_eq!(body["enabled"], false);
    assert_eq!(body["publicClient"], true);
    assert_eq!(body["directAccessGrantsEnabled"], true);
    assert_eq!(body["notBefore"], 7);
    assert_eq!(db::table("protocol_mapper").count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn collections_replace_on_update(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1", "web").await?;
    app.put(client_path("acme", "c1"))
        .token(&token)
        .json(json!({
            "redirectUris": ["https://a", "https://b"], "webOrigins": ["https://o"], "attributes": { "a": "1", "b": "2" }
        }))
        .await
        .assert_status(204);

    app.put(client_path("acme", "c1"))
        .token(&token)
        .json(json!({ "name": "Only a name" }))
        .await
        .assert_status(204);
    let body = app.get(client_path("acme", "c1")).token(&token).await.json();
    assert_eq!(body["redirectUris"], json!(["https://a", "https://b"]));
    assert_eq!(body["attributes"], json!({ "a": "1", "b": "2" }));

    app.put(client_path("acme", "c1"))
        .token(&token)
        .json(json!({ "redirectUris": ["https://c", "https://c"], "webOrigins": [], "attributes": { "c": "3" } }))
        .await
        .assert_status(204);
    let body = app.get(client_path("acme", "c1")).token(&token).await.json();
    assert_eq!(body["redirectUris"], json!(["https://c"]));
    assert_eq!(body["webOrigins"], json!([]));
    assert_eq!(body["attributes"], json!({ "c": "3" }));

    Ok(())
}

#[laravel::test]
async fn client_ids_are_unique_per_realm_on_update(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    client_row(&acme, "c1", "web").await?;
    client_row(&acme, "c2", "mobile").await?;
    client_row(&other, "c3", "api").await?;

    app.put(client_path("acme", "c2"))
        .token(&token)
        .json(json!({ "clientId": "web", "name": "Changed" }))
        .await
        .assert_status(409);
    let body = app.get(client_path("acme", "c2")).token(&token).await.json();
    assert_eq!(body["clientId"], "mobile");
    assert!(body.get("name").is_none());

    app.put(client_path("acme", "c2"))
        .token(&token)
        .json(json!({ "clientId": "mobile", "name": "Same id" }))
        .await
        .assert_status(204);
    app.put(client_path("acme", "c2"))
        .token(&token)
        .json(json!({ "clientId": "api" }))
        .await
        .assert_status(204);

    Ok(())
}

#[laravel::test]
async fn a_secret_in_an_update_is_ignored(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    create!(Client {
        id: "c1",
        client_id: "web",
        realm_id: acme.id.clone(),
        secret: "original",
    })
    .await?;

    app.put(client_path("acme", "c1"))
        .token(&token)
        .json(json!({ "secret": "changed" }))
        .await
        .assert_status(204);

    let body = app.get(client_path("acme", "c1")).token(&token).await.json();
    assert_eq!(body["secret"], "original");

    Ok(())
}

#[laravel::test]
async fn invalid_update_bodies_are_rejected(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1", "web").await?;
    let long = "a".repeat(256);

    for body in [
        json!([]),
        json!({ "clientId": "" }),
        json!({ "clientId": "   " }),
        json!({ "clientId": long }),
        json!({ "enabled": "yes" }),
        json!({ "name": long }),
        json!({ "name": "a\u{0}" }),
        json!({ "redirectUris": [5] }),
        json!({ "attributes": { "k": [] } }),
        json!({ "name": "Rejected", "notBefore": 1.5 }),
    ] {
        let response = app
            .put(client_path("acme", "c1"))
            .token(&token)
            .json(body.clone())
            .await;
        response.assert_status(400);
        assert!(response.json()["errorMessage"].is_string(), "no message for {body}");
    }
    app.put(client_path("acme", "c1"))
        .token(&token)
        .body("not json")
        .await
        .assert_status(400);

    let body = app.get(client_path("acme", "c1")).token(&token).await.json();
    assert_eq!(body["clientId"], "web");
    assert!(body.get("name").is_none());

    Ok(())
}

#[laravel::test]
async fn updating_a_client_of_another_realm_or_an_unknown_client_is_a_404(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;
    let other = realm_row("other").await?;
    client_row(&other, "c1", "web").await?;

    app.put(client_path("acme", "c1"))
        .token(&token)
        .json(json!({ "name": "Hacked" }))
        .await
        .assert_status(404);
    app.put(client_path("acme", "nope"))
        .token(&token)
        .json(json!({}))
        .await
        .assert_status(404);
    app.put(client_path("nope", "c1"))
        .token(&token)
        .json(json!({}))
        .await
        .assert_status(404);

    let body = app.get(client_path("other", "c1")).token(&token).await.json();
    assert!(body.get("name").is_none());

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

async fn shared_rows(realm: &Realm) -> laravel::Result<()> {
    db::table("client_scope")
        .insert(values! { id: "scope", name: "profile", realm_id: realm.id.clone() })
        .await?;
    create!(UserSession {
        id: "session",
        realm_id: realm.id.clone(),
        user_id: "nobody"
    })
    .await?;
    db::table("offline_user_session")
        .insert(values! {
            user_session_id: "offline", user_id: "nobody", realm_id: realm.id.clone(),
            created_on: 1, offline_flag: "1", last_session_refresh: 1
        })
        .await?;

    Ok(())
}

async fn filled_client(realm: &Realm, name: &str) -> laravel::Result<Client> {
    let id = |kind: &str| format!("{kind}-{name}");
    let client = client_row(realm, &id("client"), name).await?;

    db::table("client_attributes")
        .insert(values! { client_id: client.id.clone(), name: "k", value: "v" })
        .await?;
    db::table("redirect_uris")
        .insert(values! { client_id: client.id.clone(), value: "https://a" })
        .await?;
    db::table("web_origins")
        .insert(values! { client_id: client.id.clone(), value: "https://a" })
        .await?;
    db::table("protocol_mapper")
        .insert(values! { id: id("mapper"), name: "m", protocol: "openid-connect", protocol_mapper_name: "x", client_id: client.id.clone() })
        .await?;
    db::table("client_scope_client")
        .insert(values! { client_id: client.id.clone(), scope_id: "scope", default_scope: true })
        .await?;
    db::table("client_auth_flow_bindings")
        .insert(values! { client_id: client.id.clone(), binding_name: "browser_flow" })
        .await?;
    create!(KeycloakRole {
        id: id("role"),
        name: "manage",
        client_role: true,
        client: client.id.clone(),
        client_realm_constraint: client.id.clone(),
        realm_id: realm.id.clone()
    })
    .await?;
    db::table("scope_mapping")
        .insert(values! { client_id: client.id.clone(), role_id: id("role") })
        .await?;
    create!(ClientSession {
        id: id("client-session"),
        client_id: client.id.clone(),
        session_id: "session",
        realm_id: realm.id.clone()
    })
    .await?;
    db::table("offline_client_session")
        .insert(values! {
            user_session_id: "offline", client_id: client.id.clone(), offline_flag: "1",
            client_storage_provider: id("local"), external_client_id: "local"
        })
        .await?;

    Ok(client)
}

#[laravel::test]
async fn deleting_a_client_requires_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.delete("/admin/realms/master/clients/x").await.assert_status(401);

    Ok(())
}

#[laravel::test]
async fn deleting_a_client_removes_everything_that_belongs_to_it(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    shared_rows(&acme).await?;
    filled_client(&acme, "keeper").await?;
    let before = snapshot().await?;
    filled_client(&acme, "goner").await?;
    assert_ne!(snapshot().await?, before);

    app.delete(client_path("acme", "client-goner"))
        .token(&token)
        .await
        .assert_status(204);

    assert_eq!(snapshot().await?, before);
    app.get(client_path("acme", "client-goner"))
        .token(&token)
        .await
        .assert_status(404);
    app.get(client_path("acme", "client-keeper"))
        .token(&token)
        .await
        .assert_status(200);

    Ok(())
}

#[laravel::test]
async fn a_deleted_client_cannot_log_in(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    create_signing_key(&acme.id).await?;
    let user = create!(UserEntity {
        id: "u1",
        username: "jo",
        realm_id: acme.id.clone(),
        enabled: true,
        email_constraint: uuid::Uuid::new_v4().to_string()
    })
    .await?;
    set_password(&user.id, "secret").await?;
    let id = created_id(
        &app,
        &token,
        "acme",
        json!({ "clientId": "web", "publicClient": true, "directAccessGrantsEnabled": true }),
    )
    .await;
    let login = || {
        app.post("/realms/acme/protocol/openid-connect/token").form([
            ("grant_type", "password"),
            ("client_id", "web"),
            ("username", "jo"),
            ("password", "secret"),
        ])
    };
    login().await.assert_status(200);

    app.delete(client_path("acme", &id))
        .token(&token)
        .await
        .assert_status(204);

    login().await.assert_status(401);

    Ok(())
}

#[laravel::test]
async fn deleting_a_client_of_another_realm_or_an_unknown_client_is_a_404(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;
    let other = realm_row("other").await?;
    client_row(&other, "c1", "web").await?;

    app.delete(client_path("acme", "c1"))
        .token(&token)
        .await
        .assert_status(404);
    app.delete(client_path("acme", "nope"))
        .token(&token)
        .await
        .assert_status(404);
    app.delete(client_path("nope", "c1"))
        .token(&token)
        .await
        .assert_status(404);

    app.get(client_path("other", "c1"))
        .token(&token)
        .await
        .assert_status(200);

    Ok(())
}

#[laravel::test]
async fn the_master_admin_client_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let admin_cli = Client::query()
        .filter(Client::client_id.eq("admin-cli"))
        .first()
        .await?
        .expect("the seeded admin client");

    let response = app.delete(client_path("master", &admin_cli.id)).token(&token).await;
    response.assert_status(400);
    assert!(response.json()["errorMessage"].is_string());
    app.get(client_path("master", &admin_cli.id))
        .token(&token)
        .await
        .assert_status(200);

    Ok(())
}

async fn login_status(app: &Application, expected: u16) {
    app.post("/realms/acme/protocol/openid-connect/token")
        .form([
            ("grant_type", "password"),
            ("client_id", "web"),
            ("username", "jo"),
            ("password", "secret"),
        ])
        .await
        .assert_status(expected);
}

#[laravel::test]
async fn switching_the_client_type_keeps_the_secret_in_step(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    create_signing_key(&acme.id).await?;
    let user = create!(UserEntity {
        id: "u1",
        username: "jo",
        realm_id: acme.id.clone(),
        enabled: true,
        email_constraint: uuid::Uuid::new_v4().to_string()
    })
    .await?;
    set_password(&user.id, "secret").await?;
    let id = created_id(
        &app,
        &token,
        "acme",
        json!({ "clientId": "web", "directAccessGrantsEnabled": true }),
    )
    .await;
    let stored = || async {
        Client::query()
            .filter(Client::id.eq(id.as_str()))
            .first()
            .await
            .map(|c| c.expect("a client").secret)
    };
    assert!(stored().await?.is_some());

    app.put(client_path("acme", &id))
        .token(&token)
        .json(json!({ "publicClient": true, "secret": "x" }))
        .await
        .assert_status(204);
    assert_eq!(stored().await?, None);
    login_status(&app, 200).await;

    app.put(client_path("acme", &id))
        .token(&token)
        .json(json!({ "publicClient": false, "secret": "x" }))
        .await
        .assert_status(204);
    let secret = stored().await?.expect("a generated secret");
    assert_eq!(secret.len(), 32);
    assert_ne!(secret, "x");
    let body = app.get(client_path("acme", &id)).token(&token).await.json();
    assert_eq!(body["secret"], secret.as_str());

    app.put(client_path("acme", &id))
        .token(&token)
        .json(json!({ "name": "Renamed" }))
        .await
        .assert_status(204);
    assert_eq!(stored().await?, Some(secret));

    app.put(client_path("acme", &id))
        .token(&token)
        .json(json!({ "bearerOnly": true }))
        .await
        .assert_status(204);
    assert_eq!(stored().await?, None);

    Ok(())
}

#[laravel::test]
async fn the_master_admin_client_cannot_be_locked_out(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let admin_cli = Client::query()
        .filter(Client::client_id.eq("admin-cli"))
        .first()
        .await?
        .expect("the seeded admin client");
    let path = client_path("master", &admin_cli.id);

    for body in [
        json!({ "enabled": false }),
        json!({ "directAccessGrantsEnabled": false }),
        json!({ "publicClient": false }),
        json!({ "bearerOnly": true }),
        json!({ "clientId": "renamed" }),
    ] {
        let response = app.put(&path).token(&token).json(body.clone()).await;
        response.assert_status(400);
        assert!(response.json()["errorMessage"].is_string(), "{body}");
    }

    app.put(&path)
        .token(&token)
        .json(json!({ "clientId": "admin-cli", "enabled": true, "publicClient": true, "name": "CLI" }))
        .await
        .assert_status(204);
    admin_token(&app).await?;

    Ok(())
}
