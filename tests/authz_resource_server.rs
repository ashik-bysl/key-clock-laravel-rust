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

async fn scope_with(
    server: &str,
    id: &str,
    name: &str,
    icon: Option<&str>,
    display: Option<&str>,
) -> laravel::Result<()> {
    db::table("resource_server_scope")
        .insert(values! { id: id, name: name, resource_server_id: server, icon_uri: icon, display_name: display })
        .await?;

    Ok(())
}

async fn resource_row(server: &str, id: &str, name: &str) -> laravel::Result<()> {
    db::table("resource_server_resource")
        .insert(values! { id: id, name: name, owner: server, resource_server_id: server })
        .await?;

    Ok(())
}

async fn policy_row(server: &str, id: &str, name: &str, kind: &str) -> laravel::Result<()> {
    db::table("resource_server_policy")
        .insert(values! { id: id, name: name, type: kind, resource_server_id: server })
        .await?;

    Ok(())
}

async fn link(table: &str, left: (&str, &str), right: (&str, &str)) -> laravel::Result<()> {
    db::table(table)
        .insert(db::Values::new().set(left.0, left.1).set(right.0, right.1))
        .await?;

    Ok(())
}

fn scopes_path(client: &str) -> String {
    format!("{}/scope", server_path(client))
}

fn names_of(list: &Value) -> Vec<String> {
    list.as_array()
        .expect("a list")
        .iter()
        .map(|item| item["name"].as_str().expect("a name").to_string())
        .collect()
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

#[laravel::test]
async fn an_admin_lists_authorization_scopes(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1").await?;
    client_row(&acme, "c2").await?;
    server_row("c1").await?;
    server_row("c2").await?;
    scope_with("c1", "s3", "Write", None, None).await?;
    scope_with("c1", "s1", "read", Some("http://i/x.png"), Some("Reading")).await?;
    scope_with("c1", "s2", "delete", None, None).await?;
    scope_with("c2", "s9", "outsider", None, None).await?;

    let list = |query: &'static str| {
        let app = &app;
        let token = &token;

        async move {
            let response = app.get(format!("{}{query}", scopes_path("c1"))).token(token).await;
            response.assert_status(200);
            response.json()
        }
    };

    let all = list("").await;
    assert_eq!(names_of(&all), ["delete", "read", "Write"]);
    assert_eq!(all[0], json!({"id": "s2", "name": "delete"}));
    assert_eq!(
        all[1],
        json!({"id": "s1", "name": "read", "iconUri": "http://i/x.png", "displayName": "Reading"})
    );
    assert_eq!(names_of(&list("?name=RE").await), ["read"]);
    assert_eq!(names_of(&list("?name=e").await), ["delete", "read", "Write"]);
    assert_eq!(names_of(&list("?scopeId=s3").await), ["Write"]);
    assert_eq!(names_of(&list("?scopeId=s9").await), Vec::<String>::new());
    assert_eq!(names_of(&list("?first=1&max=1").await), ["read"]);
    assert_eq!(names_of(&list("?first=5&max=1").await), Vec::<String>::new());
    assert_eq!(names_of(&list("?first=-1&max=abc").await).len(), 3);
    assert_eq!(names_of(&list("?max=0").await).len(), 3);
    assert_eq!(list("?name=nothing").await, json!([]));

    let nul = app.get(format!("{}?name=a%00b", scopes_path("c1"))).token(&token).await;
    nul.assert_status(400);

    Ok(())
}

#[laravel::test]
async fn an_admin_gets_and_searches_scopes(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1").await?;
    client_row(&acme, "c2").await?;
    server_row("c1").await?;
    server_row("c2").await?;
    scope_with("c1", "s1", "read", None, Some("Reading")).await?;
    scope_with("c2", "s9", "read", None, None).await?;

    let one = app.get(format!("{}/s1", scopes_path("c1"))).token(&token).await;
    one.assert_status(200);
    assert_eq!(
        one.json(),
        json!({"id": "s1", "name": "read", "displayName": "Reading"})
    );

    let found = app
        .get(format!("{}/search?name=read", scopes_path("c1")))
        .token(&token)
        .await;
    found.assert_status(200);
    assert_eq!(found.json()["id"], "s1");

    let other = app
        .get(format!("{}/search?name=read", scopes_path("c2")))
        .token(&token)
        .await;
    assert_eq!(other.json()["id"], "s9");

    for name in ["rea", "READ", "nothing"] {
        let none = app
            .get(format!("{}/search?name={name}", scopes_path("c1")))
            .token(&token)
            .await;
        none.assert_status(204);
        assert_eq!(none.text(), "");
    }

    for query in ["", "?name=", "?other=read"] {
        app.get(format!("{}/search{query}", scopes_path("c1")))
            .token(&token)
            .await
            .assert_status(400);
    }
    app.get(format!("{}/search?name=a%00b", scopes_path("c1")))
        .token(&token)
        .await
        .assert_status(400);

    Ok(())
}

#[laravel::test]
async fn scope_links_show_the_linked_resources_and_permissions(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1").await?;
    server_row("c1").await?;
    scope_row("c1", "s1", "read").await?;
    scope_row("c1", "s2", "write").await?;
    resource_row("c1", "r2", "zebra").await?;
    resource_row("c1", "r1", "album").await?;
    resource_row("c1", "r3", "other").await?;
    db::table("resource_server_resource")
        .filter(db::col("id").eq("r1"))
        .update(
            values! { type: "photo", icon_uri: "http://i/a.png", display_name: "Album", owner_managed_access: true },
        )
        .await?;
    link("resource_uris", ("resource_id", "r1"), ("value", "/b")).await?;
    link("resource_uris", ("resource_id", "r1"), ("value", "/a")).await?;
    link("resource_scope", ("resource_id", "r1"), ("scope_id", "s1")).await?;
    link("resource_scope", ("resource_id", "r2"), ("scope_id", "s1")).await?;
    link("resource_scope", ("resource_id", "r3"), ("scope_id", "s2")).await?;
    policy_row("c1", "p2", "write perm", "scope").await?;
    policy_row("c1", "p1", "read perm", "scope").await?;
    policy_row("c1", "p3", "res perm", "resource").await?;
    policy_row("c1", "p4", "a role", "role").await?;
    policy_row("c1", "p5", "other scope", "scope").await?;
    db::table("resource_server_policy")
        .filter(db::col("id").eq("p1"))
        .update(values! { description: "reads", logic: 1_i16, decision_strategy: 2_i16 })
        .await?;
    for policy in ["p1", "p2", "p3", "p4"] {
        link("scope_policy", ("scope_id", "s1"), ("policy_id", policy)).await?;
    }
    link("scope_policy", ("scope_id", "s2"), ("policy_id", "p5")).await?;

    let resources = app
        .get(format!("{}/s1/resources", scopes_path("c1")))
        .token(&token)
        .await;
    resources.assert_status(200);
    assert_eq!(
        resources.json(),
        json!([
            {
                "_id": "r1", "name": "album", "type": "photo", "icon_uri": "http://i/a.png",
                "displayName": "Album", "ownerManagedAccess": true, "owner": {"id": "c1"},
                "uris": ["/a", "/b"]
            },
            {"_id": "r2", "name": "zebra", "ownerManagedAccess": false, "owner": {"id": "c1"}}
        ])
    );

    let permissions = app
        .get(format!("{}/s1/permissions", scopes_path("c1")))
        .token(&token)
        .await;
    permissions.assert_status(200);
    assert_eq!(
        permissions.json(),
        json!([
            {
                "id": "p1", "name": "read perm", "description": "reads", "type": "scope",
                "logic": "NEGATIVE", "decisionStrategy": "CONSENSUS"
            },
            {"id": "p3", "name": "res perm", "type": "resource", "logic": "POSITIVE", "decisionStrategy": "UNANIMOUS"},
            {"id": "p2", "name": "write perm", "type": "scope", "logic": "POSITIVE", "decisionStrategy": "UNANIMOUS"}
        ])
    );

    let empty = app
        .get(format!("{}/s2/permissions", scopes_path("c1")))
        .token(&token)
        .await
        .json();
    assert_eq!(names_of(&empty), ["other scope"]);
    scope_row("c1", "s3", "idle").await?;
    for path in ["resources", "permissions"] {
        let none = app.get(format!("{}/s3/{path}", scopes_path("c1"))).token(&token).await;
        none.assert_status(200);
        assert_eq!(none.json(), json!([]));
    }

    Ok(())
}

#[laravel::test]
async fn foreign_clients_servers_and_scopes_are_404_on_scope_reads(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    client_row(&acme, "c1").await?;
    client_row(&acme, "c2").await?;
    client_row(&acme, "plain").await?;
    client_row(&other, "c9").await?;
    server_row("c1").await?;
    server_row("c2").await?;
    server_row("c9").await?;
    scope_row("c1", "s1", "read").await?;
    scope_row("c2", "s2", "mine").await?;
    scope_row("c9", "s9", "outsider").await?;
    let long = "x".repeat(4000);

    for path in ["", "/search?name=read", "/s1", "/s1/resources", "/s1/permissions"] {
        for client in ["c9", "%00", "missing", long.as_str()] {
            let response = app.get(format!("{}{path}", scopes_path(client))).token(&token).await;
            response.assert_status(404);
            assert_eq!(response.json()["errorMessage"], "Client not found.", "{client} {path}");
        }

        let response = app.get(format!("{}{path}", scopes_path("plain"))).token(&token).await;
        response.assert_status(404);
        assert_eq!(response.json()["errorMessage"], "Resource server not found.", "{path}");

        let missing = app
            .get(format!(
                "/admin/realms/missing/clients/c1/authz/resource-server/scope{path}"
            ))
            .token(&token)
            .await;
        missing.assert_status(404);
        assert_eq!(missing.json()["errorMessage"], "Realm not found.");
    }

    for scope in ["s2", "s9", "c1", "%00", "missing", long.as_str()] {
        for path in ["", "/resources", "/permissions"] {
            let response = app
                .get(format!("{}/{scope}{path}", scopes_path("c1")))
                .token(&token)
                .await;
            response.assert_status(404);
            assert_eq!(
                response.json()["errorMessage"],
                "Authorization scope not found.",
                "{scope} {path}"
            );
        }
    }

    for path in ["", "/s1", "/s1/resources", "/s1/permissions"] {
        app.get(format!("{}{path}", scopes_path("c1"))).await.assert_status(401);
    }

    Ok(())
}

#[laravel::test]
async fn an_admin_manages_authorization_scopes(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1").await?;
    server_row("c1").await?;

    let created = app
        .post(scopes_path("c1"))
        .token(&token)
        .json(json!({"name": "read", "iconUri": "http://i/r.png", "displayName": "Reading", "id": "ignored"}))
        .await;
    created.assert_status(201);
    let body = created.json();
    let id = body["id"].as_str().expect("an id").to_string();
    assert_ne!(id, "ignored");
    assert_eq!(
        body,
        json!({"id": id, "name": "read", "iconUri": "http://i/r.png", "displayName": "Reading"})
    );
    assert_eq!(
        count_where("resource_server_scope", "resource_server_id", "c1").await?,
        1
    );

    let plain = app
        .post(scopes_path("c1"))
        .token(&token)
        .json(json!({"name": "write"}))
        .await;
    plain.assert_status(201);
    assert_eq!(plain.json()["name"], "write");
    assert!(plain.json().get("iconUri").is_none());

    app.put(format!("{}/{id}", scopes_path("c1")))
        .token(&token)
        .json(json!({"id": "ignored", "name": "reads", "iconUri": null}))
        .await
        .assert_status(204);
    let changed = app
        .get(format!("{}/{id}", scopes_path("c1")))
        .token(&token)
        .await
        .json();
    assert_eq!(
        changed,
        json!({"id": id, "name": "reads"}),
        "fields left out are cleared"
    );

    let gone = app.delete(format!("{}/{id}", scopes_path("c1"))).token(&token).await;
    gone.assert_status(204);
    assert_eq!(gone.text(), "");
    app.get(format!("{}/{id}", scopes_path("c1")))
        .token(&token)
        .await
        .assert_status(404);
    app.delete(format!("{}/{id}", scopes_path("c1")))
        .token(&token)
        .await
        .assert_status(404);
    let left = app.get(scopes_path("c1")).token(&token).await.json();
    assert_eq!(names_of(&left), ["write"]);

    Ok(())
}

#[laravel::test]
async fn scope_names_are_unique_per_resource_server(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1").await?;
    client_row(&acme, "c2").await?;
    server_row("c1").await?;
    server_row("c2").await?;
    scope_row("c1", "s1", "read").await?;
    scope_row("c1", "s2", "write").await?;

    let dup = app
        .post(scopes_path("c1"))
        .token(&token)
        .json(json!({"name": "read"}))
        .await;
    dup.assert_status(409);
    assert_eq!(dup.json()["errorMessage"], "Authorization scope already exists.");
    assert_eq!(
        count_where("resource_server_scope", "resource_server_id", "c1").await?,
        2
    );

    app.post(scopes_path("c2"))
        .token(&token)
        .json(json!({"name": "read"}))
        .await
        .assert_status(201);

    let rename = app
        .put(format!("{}/s2", scopes_path("c1")))
        .token(&token)
        .json(json!({"name": "read", "displayName": "changed"}))
        .await;
    rename.assert_status(409);
    let kept = app.get(format!("{}/s2", scopes_path("c1"))).token(&token).await.json();
    assert_eq!(kept, json!({"id": "s2", "name": "write"}), "nothing changed");

    app.put(format!("{}/s2", scopes_path("c1")))
        .token(&token)
        .json(json!({"name": "write", "displayName": "Writing"}))
        .await
        .assert_status(204);
    app.put(format!("{}/s1", scopes_path("c1")))
        .token(&token)
        .json(json!({"name": "Read"}))
        .await
        .assert_status(204);

    Ok(())
}

#[laravel::test]
async fn deleting_a_scope_detaches_it_and_keeps_resources_and_policies(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1").await?;
    server_row("c1").await?;
    scope_row("c1", "s1", "read").await?;
    scope_row("c1", "s2", "write").await?;
    resource_row("c1", "r1", "album").await?;
    policy_row("c1", "p1", "perm", "scope").await?;
    link("resource_scope", ("resource_id", "r1"), ("scope_id", "s1")).await?;
    link("resource_scope", ("resource_id", "r1"), ("scope_id", "s2")).await?;
    link("scope_policy", ("scope_id", "s1"), ("policy_id", "p1")).await?;
    link("scope_policy", ("scope_id", "s2"), ("policy_id", "p1")).await?;
    for (id, scope) in [("t1", "s1"), ("t2", "s2")] {
        db::table("resource_server_perm_ticket")
            .insert(values! {
                id: id, owner: "o", requester: "q", created_timestamp: 1_i64,
                resource_id: "r1", scope_id: scope, resource_server_id: "c1"
            })
            .await?;
    }

    app.delete(format!("{}/s1", scopes_path("c1")))
        .token(&token)
        .await
        .assert_status(204);

    assert_eq!(count_where("resource_scope", "scope_id", "s1").await?, 0);
    assert_eq!(count_where("scope_policy", "scope_id", "s1").await?, 0);
    assert_eq!(count_where("resource_scope", "scope_id", "s2").await?, 1);
    assert_eq!(count_where("scope_policy", "scope_id", "s2").await?, 1);
    assert_eq!(
        count_where("resource_server_perm_ticket", "id", "t1").await?,
        0,
        "a ticket for the scope goes"
    );
    assert_eq!(count_where("resource_server_perm_ticket", "id", "t2").await?, 1);
    assert_eq!(count_where("resource_server_resource", "id", "r1").await?, 1);
    assert_eq!(count_where("resource_server_policy", "id", "p1").await?, 1);
    let resources = app
        .get(format!("{}/s2/resources", scopes_path("c1")))
        .token(&token)
        .await
        .json();
    assert_eq!(names_of(&resources), ["album"]);
    let permissions = app
        .get(format!("{}/s2/permissions", scopes_path("c1")))
        .token(&token)
        .await
        .json();
    assert_eq!(names_of(&permissions), ["perm"]);

    Ok(())
}

#[laravel::test]
async fn foreign_clients_servers_and_scopes_are_404_on_scope_writes(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    client_row(&acme, "c1").await?;
    client_row(&acme, "c2").await?;
    client_row(&acme, "plain").await?;
    client_row(&other, "c9").await?;
    server_row("c1").await?;
    server_row("c2").await?;
    server_row("c9").await?;
    scope_row("c1", "s1", "read").await?;
    scope_row("c2", "s2", "mine").await?;
    scope_row("c9", "s9", "outsider").await?;
    let long = "x".repeat(4000);
    let body = json!({"name": "x"});

    for client in ["c9", "%00", "missing", long.as_str()] {
        for response in [
            app.post(scopes_path(client)).token(&token).json(body.clone()).await,
            app.put(format!("{}/s1", scopes_path(client)))
                .token(&token)
                .json(body.clone())
                .await,
            app.delete(format!("{}/s1", scopes_path(client))).token(&token).await,
        ] {
            response.assert_status(404);
            assert_eq!(response.json()["errorMessage"], "Client not found.", "{client}");
        }
    }

    for response in [
        app.post(scopes_path("plain")).token(&token).json(body.clone()).await,
        app.put(format!("{}/s1", scopes_path("plain")))
            .token(&token)
            .json(body.clone())
            .await,
        app.delete(format!("{}/s1", scopes_path("plain"))).token(&token).await,
    ] {
        response.assert_status(404);
        assert_eq!(response.json()["errorMessage"], "Resource server not found.");
    }

    for scope in ["s2", "s9", "c1", "%00", "missing", long.as_str()] {
        for response in [
            app.put(format!("{}/{scope}", scopes_path("c1")))
                .token(&token)
                .json(body.clone())
                .await,
            app.delete(format!("{}/{scope}", scopes_path("c1"))).token(&token).await,
        ] {
            response.assert_status(404);
            assert_eq!(
                response.json()["errorMessage"],
                "Authorization scope not found.",
                "{scope}"
            );
        }
    }

    let realm = "/admin/realms/missing/clients/c1/authz/resource-server/scope";
    for response in [
        app.post(realm).token(&token).json(body.clone()).await,
        app.put(format!("{realm}/s1")).token(&token).json(body.clone()).await,
        app.delete(format!("{realm}/s1")).token(&token).await,
    ] {
        response.assert_status(404);
        assert_eq!(response.json()["errorMessage"], "Realm not found.");
    }

    assert_eq!(count_where("resource_server_scope", "id", "s1").await?, 1);
    assert_eq!(count_where("resource_server_scope", "id", "s2").await?, 1);
    assert_eq!(count_where("resource_server_scope", "id", "s9").await?, 1);
    let kept = app.get(format!("{}/s1", scopes_path("c1"))).token(&token).await.json();
    assert_eq!(kept["name"], "read");

    for response in [
        app.post(scopes_path("c1")).json(body.clone()).await,
        app.put(format!("{}/s1", scopes_path("c1"))).json(body).await,
        app.delete(format!("{}/s1", scopes_path("c1"))).await,
    ] {
        response.assert_status(401);
    }

    Ok(())
}

#[laravel::test]
async fn invalid_scopes_are_400(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1").await?;
    server_row("c1").await?;
    scope_row("c1", "s1", "read").await?;
    let long = "x".repeat(256);

    let bad = [
        json!([]),
        json!("text"),
        json!(5),
        json!({}),
        json!({"name": null}),
        json!({"name": ""}),
        json!({"name": 5}),
        json!({"name": ["a"]}),
        json!({"name": "a\u{0}b"}),
        json!({"name": long}),
        json!({"name": "x", "iconUri": 5}),
        json!({"name": "x", "iconUri": long}),
        json!({"name": "x", "iconUri": "a\u{0}b"}),
        json!({"name": "x", "displayName": ["a"]}),
        json!({"name": "x", "displayName": long}),
        json!({"name": "x", "displayName": "a\u{0}b"}),
    ];

    for body in &bad {
        let created = app.post(scopes_path("c1")).token(&token).json(body.clone()).await;
        assert_eq!(created.status(), 400, "{body}");
        let updated = app
            .put(format!("{}/s1", scopes_path("c1")))
            .token(&token)
            .json(body.clone())
            .await;
        assert_eq!(updated.status(), 400, "{body}");
    }

    for kind in ["application/json", "multipart/form-data; boundary=x"] {
        let body = if kind.starts_with("multipart") { "x" } else { "{" };
        app.post(scopes_path("c1"))
            .token(&token)
            .body(body)
            .header("content-type", kind)
            .await
            .assert_status(400);
        app.put(format!("{}/s1", scopes_path("c1")))
            .token(&token)
            .body(body)
            .header("content-type", kind)
            .await
            .assert_status(400);
    }

    assert_eq!(
        count_where("resource_server_scope", "resource_server_id", "c1").await?,
        1
    );
    let kept = app.get(format!("{}/s1", scopes_path("c1"))).token(&token).await.json();
    assert_eq!(kept, json!({"id": "s1", "name": "read"}));

    let edge = app
        .post(scopes_path("c1"))
        .token(&token)
        .json(json!({"name": "é".repeat(255), "displayName": "d".repeat(255)}))
        .await;
    edge.assert_status(201);

    Ok(())
}

#[laravel::test]
async fn enabling_the_flag_on_a_vanished_client_creates_nothing(_app: Application) -> laravel::Result<()> {
    let acme = realm_row("acme").await?;
    let client = client_row(&acme, "c1").await?;
    db::table("client").filter(db::col("id").eq("c1")).delete().await?;
    let body = json!({"authorizationServicesEnabled": true});
    let body = body.as_object().expect("an object");

    let outcome = app::actions::clients::lifecycle::update_client(&acme, &client, body).await?;

    assert!(matches!(outcome, app::actions::clients::lifecycle::ClientOutcome::Gone));
    assert_eq!(count_where("resource_server", "id", "c1").await?, 0);

    Ok(())
}
