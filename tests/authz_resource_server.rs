use app::actions::auth::seed::seed_admin;
use app::models::{Client, Realm};
use laravel::db::{self, values};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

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

async fn client_row(realm: &Realm, id: &str) -> laravel::Result<Client> {
    create!(Client {
        id: id,
        client_id: format!("client-{id}"),
        realm_id: realm.id.clone(),
        enabled: true
    })
    .await
}

async fn server_row(client: &str) -> laravel::Result<()> {
    db::table("resource_server")
        .insert(
            values! { id: client, allow_rs_remote_mgmt: false, policy_enforce_mode: 0_i16, decision_strategy: 1_i16 },
        )
        .await?;

    Ok(())
}

async fn scope_row(server: &str, id: &str, name: &str) -> laravel::Result<()> {
    db::table("resource_server_scope")
        .insert(values! { id: id, name: name, resource_server_id: server })
        .await?;

    Ok(())
}

async fn count_where(table: &str, column: &str, value: &str) -> laravel::Result<u64> {
    db::table(table).filter(db::col(column).eq(value)).count().await
}

fn server_path(client: &str) -> String {
    format!("/admin/realms/acme/clients/{client}/authz/resource-server")
}

async fn client_flag(app: &Application, token: &str, client: &str) -> Value {
    let response = app
        .get(format!("/admin/realms/acme/clients/{client}"))
        .token(token)
        .await;
    response.assert_status(200);

    response.json()["authorizationServicesEnabled"].clone()
}

#[laravel::test]
async fn authz_routes_require_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;
    let path = "/admin/realms/master/clients/c1/authz/resource-server";

    app.get(path).await.assert_status(401);
    app.put(path).json(json!({})).await.assert_status(401);

    Ok(())
}

#[laravel::test]
async fn authorization_services_follow_the_client_flag(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1").await?;
    let client = "/admin/realms/acme/clients/c1";

    assert_eq!(client_flag(&app, &token, "c1").await, json!(false));
    let none = app.get(server_path("c1")).token(&token).await;
    none.assert_status(404);
    assert_eq!(none.json()["errorMessage"], "Resource server not found.");

    app.put(client)
        .token(&token)
        .json(json!({"authorizationServicesEnabled": true}))
        .await
        .assert_status(204);
    assert_eq!(client_flag(&app, &token, "c1").await, json!(true));
    assert_eq!(count_where("resource_server", "id", "c1").await?, 1);

    app.put(server_path("c1"))
        .token(&token)
        .json(json!({"policyEnforcementMode": "DISABLED"}))
        .await
        .assert_status(204);
    app.put(client)
        .token(&token)
        .json(json!({"authorizationServicesEnabled": true, "description": "again"}))
        .await
        .assert_status(204);
    assert_eq!(count_where("resource_server", "id", "c1").await?, 1);
    let kept = app.get(server_path("c1")).token(&token).await.json();
    assert_eq!(kept["policyEnforcementMode"], "DISABLED", "enabling again is a no-op");

    let created = app
        .post("/admin/realms/acme/clients")
        .token(&token)
        .json(json!({"clientId": "api", "authorizationServicesEnabled": true}))
        .await;
    created.assert_status(201);
    let id = created
        .header("Location")
        .expect("a location")
        .rsplit('/')
        .next()
        .expect("an id")
        .to_string();
    assert_eq!(client_flag(&app, &token, &id).await, json!(true));
    assert_eq!(count_where("resource_server", "id", &id).await?, 1);

    scope_row("c1", "s1", "read").await?;
    app.put(client)
        .token(&token)
        .json(json!({"authorizationServicesEnabled": false}))
        .await
        .assert_status(204);
    assert_eq!(client_flag(&app, &token, "c1").await, json!(false));
    assert_eq!(count_where("resource_server", "id", "c1").await?, 0);
    assert_eq!(
        count_where("resource_server_scope", "resource_server_id", "c1").await?,
        0
    );
    assert_eq!(
        count_where("resource_server", "id", &id).await?,
        1,
        "another client keeps its server"
    );

    app.delete(format!("/admin/realms/acme/clients/{id}"))
        .token(&token)
        .await
        .assert_status(204);
    assert_eq!(count_where("resource_server", "id", &id).await?, 0);

    Ok(())
}

#[laravel::test]
async fn authorization_services_need_a_confidential_client(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1").await?;
    let client = "/admin/realms/acme/clients/c1";

    for flag in ["publicClient", "bearerOnly"] {
        let response = app
            .put(client)
            .token(&token)
            .json(json!({flag: true, "authorizationServicesEnabled": true}))
            .await;
        response.assert_status(400);
        assert_eq!(
            response.json()["errorMessage"],
            "Authorization services need a confidential client."
        );

        let created = app
            .post("/admin/realms/acme/clients")
            .token(&token)
            .json(json!({"clientId": format!("new-{flag}"), flag: true, "authorizationServicesEnabled": true}))
            .await;
        created.assert_status(400);
    }
    assert_eq!(count_where("client", "client_id", "new-publicClient").await?, 0);
    assert_eq!(count_where("client", "client_id", "new-bearerOnly").await?, 0);
    assert_eq!(client_flag(&app, &token, "c1").await, json!(false));
    let rep = app.get(client).token(&token).await.json();
    assert_eq!(rep["publicClient"], false, "the refused update changed nothing");

    app.put(client)
        .token(&token)
        .json(json!({"authorizationServicesEnabled": true}))
        .await
        .assert_status(204);
    for flag in ["publicClient", "bearerOnly"] {
        let response = app.put(client).token(&token).json(json!({flag: true})).await;
        response.assert_status(400);
    }
    assert_eq!(client_flag(&app, &token, "c1").await, json!(true));
    let rep = app.get(client).token(&token).await.json();
    assert_eq!(rep["publicClient"], false);
    assert_eq!(rep["bearerOnly"], false);

    app.put(client)
        .token(&token)
        .json(json!({"publicClient": true, "authorizationServicesEnabled": false}))
        .await
        .assert_status(204);
    assert_eq!(client_flag(&app, &token, "c1").await, json!(false));

    Ok(())
}

#[laravel::test]
async fn an_admin_reads_and_updates_the_resource_server(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1").await?;
    server_row("c1").await?;

    let shown = app.get(server_path("c1")).token(&token).await;
    shown.assert_status(200);
    assert_eq!(
        shown.json(),
        json!({
            "id": "c1",
            "clientId": "client-c1",
            "name": "client-c1",
            "allowRemoteResourceManagement": false,
            "policyEnforcementMode": "ENFORCING",
            "decisionStrategy": "UNANIMOUS"
        })
    );

    for (mode, strategy) in [
        ("PERMISSIVE", "AFFIRMATIVE"),
        ("DISABLED", "CONSENSUS"),
        ("ENFORCING", "UNANIMOUS"),
    ] {
        app.put(server_path("c1"))
            .token(&token)
            .json(json!({
                "allowRemoteResourceManagement": true,
                "policyEnforcementMode": mode,
                "decisionStrategy": strategy,
                "id": "other", "clientId": "other", "name": "other", "resources": [{"name": "x"}]
            }))
            .await
            .assert_status(204);
        let shown = app.get(server_path("c1")).token(&token).await.json();
        assert_eq!(shown["policyEnforcementMode"], mode);
        assert_eq!(shown["decisionStrategy"], strategy);
        assert_eq!(shown["allowRemoteResourceManagement"], true);
        assert_eq!(shown["id"], "c1");
        assert_eq!(shown["name"], "client-c1");
    }

    app.put(server_path("c1"))
        .token(&token)
        .json(json!({"decisionStrategy": "AFFIRMATIVE"}))
        .await
        .assert_status(204);
    let shown = app.get(server_path("c1")).token(&token).await.json();
    assert_eq!(shown["decisionStrategy"], "AFFIRMATIVE");
    assert_eq!(shown["policyEnforcementMode"], "ENFORCING");
    assert_eq!(
        shown["allowRemoteResourceManagement"], true,
        "a field left out keeps its value"
    );

    app.put(server_path("c1"))
        .token(&token)
        .json(json!({}))
        .await
        .assert_status(204);

    db::table("resource_server")
        .filter(db::col("id").eq("c1"))
        .update(values! { policy_enforce_mode: 9_i16, decision_strategy: 9_i16 })
        .await?;
    let odd = app.get(server_path("c1")).token(&token).await;
    odd.assert_status(200);
    assert_eq!(odd.json()["policyEnforcementMode"], "ENFORCING");
    assert_eq!(odd.json()["decisionStrategy"], "UNANIMOUS");

    Ok(())
}

#[laravel::test]
async fn foreign_clients_servers_and_scopes_are_404_on_the_server(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    client_row(&acme, "c1").await?;
    client_row(&acme, "plain").await?;
    client_row(&other, "c9").await?;
    server_row("c1").await?;
    server_row("c9").await?;
    let long = "x".repeat(4000);

    for client in ["c9", "%00", "missing", long.as_str()] {
        let get = app.get(server_path(client)).token(&token).await;
        get.assert_status(404);
        assert_eq!(get.json()["errorMessage"], "Client not found.", "{client}");
        let put = app.put(server_path(client)).token(&token).json(json!({})).await;
        put.assert_status(404);
        assert_eq!(put.json()["errorMessage"], "Client not found.", "{client}");
    }

    for response in [
        app.get(server_path("plain")).token(&token).await,
        app.put(server_path("plain")).token(&token).json(json!({})).await,
    ] {
        response.assert_status(404);
        assert_eq!(response.json()["errorMessage"], "Resource server not found.");
    }
    assert_eq!(count_where("resource_server", "id", "plain").await?, 0);

    for response in [
        app.get("/admin/realms/missing/clients/c1/authz/resource-server")
            .token(&token)
            .await,
        app.put("/admin/realms/missing/clients/c1/authz/resource-server")
            .token(&token)
            .json(json!({}))
            .await,
    ] {
        response.assert_status(404);
        assert_eq!(response.json()["errorMessage"], "Realm not found.");
    }

    Ok(())
}

#[laravel::test]
async fn invalid_scopes_and_settings_are_400_on_the_server(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1").await?;
    server_row("c1").await?;

    let bad = [
        json!([]),
        json!("text"),
        json!({"policyEnforcementMode": "NOPE"}),
        json!({"policyEnforcementMode": 1}),
        json!({"policyEnforcementMode": "enforcing"}),
        json!({"decisionStrategy": "NOPE"}),
        json!({"decisionStrategy": false}),
        json!({"allowRemoteResourceManagement": "yes"}),
        json!({"allowRemoteResourceManagement": 1}),
    ];

    for body in &bad {
        let response = app.put(server_path("c1")).token(&token).json(body.clone()).await;
        assert_eq!(response.status(), 400, "{body}");
    }
    app.put(server_path("c1"))
        .token(&token)
        .body("{")
        .header("content-type", "application/json")
        .await
        .assert_status(400);
    app.put(server_path("c1"))
        .token(&token)
        .body("x")
        .header("content-type", "multipart/form-data; boundary=x")
        .await
        .assert_status(400);

    let kept = app.get(server_path("c1")).token(&token).await.json();
    assert_eq!(kept["policyEnforcementMode"], "ENFORCING");
    assert_eq!(kept["allowRemoteResourceManagement"], false);

    for value in [json!("true"), json!(1), json!(null), json!([true])] {
        let response = app
            .put("/admin/realms/acme/clients/c1")
            .token(&token)
            .json(json!({"authorizationServicesEnabled": value}))
            .await;
        if value.is_null() {
            continue;
        }
        assert_eq!(response.status(), 400, "{value}");
    }
    assert_eq!(client_flag(&app, &token, "c1").await, json!(true));

    Ok(())
}
