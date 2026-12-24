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

async fn resource_row(server: &str, id: &str, name: &str) -> laravel::Result<()> {
    resource_with(server, id, name, server, None).await
}

async fn resource_with(server: &str, id: &str, name: &str, owner: &str, kind: Option<&str>) -> laravel::Result<()> {
    db::table("resource_server_resource")
        .insert(values! { id: id, name: name, type: kind, owner: owner, resource_server_id: server })
        .await?;

    Ok(())
}

async fn uri_row(resource: &str, value: &str) -> laravel::Result<()> {
    db::table("resource_uris")
        .insert(values! { resource_id: resource, value: value })
        .await?;

    Ok(())
}

async fn attribute_row(resource: &str, id: &str, name: &str, value: &str) -> laravel::Result<()> {
    db::table("resource_attribute")
        .insert(values! { id: id, name: name, value: value, resource_id: resource })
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

fn resources_path(client: &str) -> String {
    format!("{}/resource", server_path(client))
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

async fn listed(app: &Application, token: &str, query: &str) -> Vec<String> {
    let response = app.get(format!("{}?{query}", resources_path("c1"))).token(token).await;
    response.assert_status(200);

    names_of(&response.json())
}

async fn world() -> laravel::Result<()> {
    let acme = realm_row("acme").await?;
    for client in ["c1", "c2", "c3"] {
        client_row(&acme, client).await?;
        server_row(client).await?;
    }
    scope_row("c1", "s1", "read").await?;
    scope_row("c1", "s2", "write").await?;
    resource_with("c1", "r1", "album", "c1", Some("photo")).await?;
    resource_with("c1", "r2", "Album 2", "u1", Some("doc")).await?;
    resource_with("c1", "r3", "zebra", "c1", None).await?;
    resource_with("c2", "r9", "album", "c2", None).await?;
    uri_row("r1", "/a").await?;
    uri_row("r1", "/a/b").await?;
    uri_row("r2", "/z").await?;
    attribute_row("r1", "a1", "k", "v1").await?;
    attribute_row("r1", "a2", "k", "v2").await?;
    attribute_row("r1", "a3", "other", "x").await?;
    link("resource_scope", ("resource_id", "r1"), ("scope_id", "s1")).await?;
    link("resource_scope", ("resource_id", "r2"), ("scope_id", "s2")).await?;
    policy_row("c1", "p1", "perm", "resource").await?;
    policy_row("c1", "p2", "role pol", "role").await?;
    policy_row("c1", "p3", "scope perm", "scope").await?;
    link("resource_policy", ("resource_id", "r1"), ("policy_id", "p1")).await?;
    link("resource_policy", ("resource_id", "r1"), ("policy_id", "p2")).await?;
    link("resource_policy", ("resource_id", "r3"), ("policy_id", "p3")).await?;

    Ok(())
}

#[laravel::test]
async fn authz_resource_routes_require_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;
    let base = "/admin/realms/master/clients/c1/authz/resource-server/resource";

    for path in [
        base.to_string(),
        format!("{base}/search?name=a"),
        format!("{base}/r1"),
        format!("{base}/r1/attributes"),
        format!("{base}/r1/permissions"),
        format!("{base}/r1/scopes"),
    ] {
        app.get(path).await.assert_status(401);
    }

    Ok(())
}

#[laravel::test]
async fn an_admin_lists_and_searches_resources(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    world().await?;

    assert_eq!(listed(&app, &token, "").await, ["album", "Album 2", "zebra"]);
    assert_eq!(listed(&app, &token, "name=ALB").await, ["album", "Album 2"]);
    assert_eq!(listed(&app, &token, "name=album&exactName=true").await, ["album"]);
    assert_eq!(
        listed(&app, &token, "name=ALB&exactName=true").await,
        Vec::<String>::new()
    );
    assert_eq!(listed(&app, &token, "uri=/a").await, ["album"]);
    assert_eq!(
        listed(&app, &token, "uri=/a/&matchingUri=true").await,
        Vec::<String>::new()
    );
    assert_eq!(listed(&app, &token, "owner=u1").await, ["Album 2"]);
    assert_eq!(listed(&app, &token, "type=photo").await, ["album"]);
    assert_eq!(listed(&app, &token, "_id=r3").await, ["zebra"]);
    assert_eq!(listed(&app, &token, "scope=s1").await, ["album"]);
    assert_eq!(listed(&app, &token, "scope=write").await, ["Album 2"]);
    assert_eq!(listed(&app, &token, "scope=missing").await, Vec::<String>::new());
    assert_eq!(listed(&app, &token, "name=album&owner=u1").await, ["Album 2"]);
    assert_eq!(listed(&app, &token, "first=1&max=1").await, ["Album 2"]);
    assert_eq!(
        listed(&app, &token, "first=-5&max=0").await,
        ["album", "Album 2", "zebra"]
    );
    assert_eq!(listed(&app, &token, "first=10").await, Vec::<String>::new());

    let brief = app.get(resources_path("c1")).token(&token).await.json();
    assert_eq!(
        brief[0],
        json!({
            "_id": "r1", "name": "album", "type": "photo", "ownerManagedAccess": false,
            "owner": {"id": "c1"}, "uris": ["/a", "/a/b"]
        })
    );

    let deep = app
        .get(format!("{}?deep=true", resources_path("c1")))
        .token(&token)
        .await
        .json();
    assert_eq!(deep[0]["scopes"], json!([{"id": "s1", "name": "read"}]));
    assert_eq!(deep[0]["attributes"], json!({"k": ["v1", "v2"], "other": ["x"]}));
    assert!(deep[2].get("scopes").is_none() && deep[2].get("attributes").is_none());

    let empty = app.get(resources_path("c3")).token(&token).await;
    empty.assert_status(200);
    assert_eq!(empty.json(), json!([]));

    app.get(format!("{}?name=a%00b", resources_path("c1")))
        .token(&token)
        .await
        .assert_status(400);
    app.get(format!("{}?scope=a%00b", resources_path("c1")))
        .token(&token)
        .await
        .assert_status(400);

    let found = app
        .get(format!("{}/search?name=album", resources_path("c1")))
        .token(&token)
        .await;
    found.assert_status(200);
    assert_eq!(found.json()["_id"], "r1");
    assert_eq!(found.json()["scopes"], json!([{"id": "s1", "name": "read"}]));

    for query in ["name=Album", "name=nothing"] {
        let none = app
            .get(format!("{}/search?{query}", resources_path("c1")))
            .token(&token)
            .await;
        none.assert_status(204);
        assert_eq!(none.text(), "");
    }
    for query in ["", "name=", "name=a%00b"] {
        app.get(format!("{}/search?{query}", resources_path("c1")))
            .token(&token)
            .await
            .assert_status(400);
    }

    Ok(())
}

#[laravel::test]
async fn an_admin_reads_resource_details(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    world().await?;
    let one = format!("{}/r1", resources_path("c1"));

    let detail = app.get(&one).token(&token).await;
    detail.assert_status(200);
    assert_eq!(detail.json()["name"], "album");
    assert_eq!(detail.json()["scopes"], json!([{"id": "s1", "name": "read"}]));
    assert_eq!(detail.json()["attributes"]["k"], json!(["v1", "v2"]));

    let attributes = app.get(format!("{one}/attributes")).token(&token).await;
    attributes.assert_status(200);
    assert_eq!(attributes.json(), json!({"k": ["v1", "v2"], "other": ["x"]}));
    let none = app
        .get(format!("{}/r3/attributes", resources_path("c1")))
        .token(&token)
        .await;
    assert_eq!(none.json(), json!({}));

    let scopes = app.get(format!("{one}/scopes")).token(&token).await.json();
    assert_eq!(scopes, json!([{"id": "s1", "name": "read"}]));
    let no_scopes = app
        .get(format!("{}/r3/scopes", resources_path("c1")))
        .token(&token)
        .await;
    assert_eq!(no_scopes.json(), json!([]));

    let permissions = app.get(format!("{one}/permissions")).token(&token).await.json();
    assert_eq!(names_of(&permissions), ["perm"]);
    assert_eq!(permissions[0]["type"], "resource");
    let other = app
        .get(format!("{}/r3/permissions", resources_path("c1")))
        .token(&token)
        .await
        .json();
    assert_eq!(names_of(&other), ["scope perm"]);

    Ok(())
}

#[laravel::test]
async fn foreign_clients_servers_and_resources_are_404_on_reads(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    world().await?;
    let other = realm_row("other").await?;
    client_row(&other, "c9").await?;
    server_row("c9").await?;
    resource_row("c9", "r9x", "outsider").await?;
    let long = "x".repeat(4000);
    let tails = [
        "",
        "/search?name=album",
        "/r1",
        "/r1/attributes",
        "/r1/permissions",
        "/r1/scopes",
    ];

    for client in ["c9", "%00", "missing", long.as_str()] {
        for tail in tails {
            let response = app.get(format!("{}{tail}", resources_path(client))).token(&token).await;
            response.assert_status(404);
            assert_eq!(response.json()["errorMessage"], "Client not found.", "{client} {tail}");
        }
    }

    create!(Client {
        id: "bare",
        client_id: "client-bare",
        realm_id: "realm-acme",
        enabled: true
    })
    .await?;
    for tail in tails {
        let response = app.get(format!("{}{tail}", resources_path("bare"))).token(&token).await;
        response.assert_status(404);
        assert_eq!(response.json()["errorMessage"], "Resource server not found.", "{tail}");
    }

    for resource in ["r9", "r9x", "c1", "%00", "missing", long.as_str()] {
        for tail in ["", "/attributes", "/permissions", "/scopes"] {
            let response = app
                .get(format!("{}/{resource}{tail}", resources_path("c1")))
                .token(&token)
                .await;
            response.assert_status(404);
            assert_eq!(
                response.json()["errorMessage"],
                "Authorization resource not found.",
                "{resource}{tail}"
            );
        }
    }

    let realm = "/admin/realms/missing/clients/c1/authz/resource-server/resource";
    for tail in tails {
        let response = app.get(format!("{realm}{tail}")).token(&token).await;
        response.assert_status(404);
        assert_eq!(response.json()["errorMessage"], "Realm not found.");
    }

    Ok(())
}

#[laravel::test]
async fn an_admin_manages_resources(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1").await?;
    server_row("c1").await?;
    scope_row("c1", "s1", "read").await?;

    let created = app
        .post(resources_path("c1"))
        .token(&token)
        .json(json!({
            "_id": "ignored", "name": "album", "type": "photo", "icon_uri": "http://i", "displayName": "Album",
            "ownerManagedAccess": true, "owner": "u1", "uris": ["/a", "/a", "/b"],
            "scopes": [{"id": "s1"}, {"name": "write"}, {"name": "write"}],
            "attributes": {"k": ["v2", "v1"]}
        }))
        .await;
    created.assert_status(201);
    let body = created.json();
    let id = body["_id"].as_str().expect("an id").to_string();
    assert_ne!(id, "ignored");
    assert!(
        created
            .header("Location")
            .expect("a Location header")
            .ends_with(&format!(
                "/admin/realms/acme/clients/c1/authz/resource-server/resource/{id}"
            ))
    );
    assert_eq!(body["owner"], json!({"id": "u1"}));
    assert_eq!(body["ownerManagedAccess"], true);
    assert_eq!(body["uris"], json!(["/a", "/b"]));
    assert_eq!(names_of(&body["scopes"]), ["read", "write"]);
    assert_eq!(body["attributes"], json!({"k": ["v1", "v2"]}));
    assert_eq!(
        count_where("resource_server_scope", "resource_server_id", "c1").await?,
        2
    );
    assert_eq!(count_where("resource_uris", "resource_id", &id).await?, 2);

    let plain = app
        .post(resources_path("c1"))
        .token(&token)
        .json(json!({"name": "plain"}))
        .await;
    plain.assert_status(201);
    assert_eq!(plain.json()["owner"], json!({"id": "c1"}));
    assert_eq!(plain.json()["ownerManagedAccess"], false);
    let by_object = app
        .post(resources_path("c1"))
        .token(&token)
        .json(json!({"name": "obj", "owner": {"id": "u2"}}))
        .await;
    assert_eq!(by_object.json()["owner"], json!({"id": "u2"}));

    let one = format!("{}/{id}", resources_path("c1"));
    app.put(&one)
        .token(&token)
        .json(json!({"_id": "x", "name": "albums", "uris": ["/c"], "scopes": [{"name": "read"}], "owner": "zzz"}))
        .await
        .assert_status(204);
    let changed = app.get(&one).token(&token).await.json();
    assert_eq!(
        changed,
        json!({
            "_id": id, "name": "albums", "ownerManagedAccess": false, "owner": {"id": "u1"},
            "uris": ["/c"], "scopes": [{"id": "s1", "name": "read"}]
        })
    );
    assert_eq!(
        count_where("resource_server_scope", "resource_server_id", "c1").await?,
        2
    );

    let gone = app.delete(&one).token(&token).await;
    gone.assert_status(204);
    assert_eq!(gone.text(), "");
    app.get(&one).token(&token).await.assert_status(404);
    app.delete(&one).token(&token).await.assert_status(404);
    for table in ["resource_uris", "resource_attribute", "resource_scope"] {
        assert_eq!(count_where(table, "resource_id", &id).await?, 0, "{table}");
    }
    assert_eq!(
        count_where("resource_server_scope", "resource_server_id", "c1").await?,
        2
    );

    Ok(())
}

#[laravel::test]
async fn resource_names_are_unique_per_owner_and_server(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1").await?;
    client_row(&acme, "c2").await?;
    server_row("c1").await?;
    server_row("c2").await?;
    resource_row("c1", "r1", "album").await?;
    resource_row("c1", "r2", "b").await?;

    let dup = app
        .post(resources_path("c1"))
        .token(&token)
        .json(json!({"name": "album"}))
        .await;
    dup.assert_status(409);
    assert_eq!(dup.json()["errorMessage"], "Authorization resource already exists.");

    let fresh = app
        .post(resources_path("c1"))
        .token(&token)
        .json(json!({"name": "album", "scopes": [{"name": "fresh"}]}))
        .await;
    fresh.assert_status(409);
    assert_eq!(
        count_where("resource_server_scope", "resource_server_id", "c1").await?,
        0
    );
    assert_eq!(
        count_where("resource_server_resource", "resource_server_id", "c1").await?,
        2
    );

    app.post(resources_path("c1"))
        .token(&token)
        .json(json!({"name": "album", "owner": "u1"}))
        .await
        .assert_status(201);
    app.post(resources_path("c2"))
        .token(&token)
        .json(json!({"name": "album"}))
        .await
        .assert_status(201);

    let rename = app
        .put(format!("{}/r2", resources_path("c1")))
        .token(&token)
        .json(json!({"name": "album", "displayName": "changed", "scopes": [{"name": "fresh"}]}))
        .await;
    rename.assert_status(409);
    let kept = app
        .get(format!("{}/r2", resources_path("c1")))
        .token(&token)
        .await
        .json();
    assert_eq!(kept["name"], "b");
    assert!(kept.get("displayName").is_none());
    assert_eq!(
        count_where("resource_server_scope", "resource_server_id", "c1").await?,
        0
    );

    app.put(format!("{}/r2", resources_path("c1")))
        .token(&token)
        .json(json!({"name": "b", "displayName": "B"}))
        .await
        .assert_status(204);

    Ok(())
}

#[laravel::test]
async fn deleting_a_resource_removes_its_own_permissions_only(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1").await?;
    server_row("c1").await?;
    scope_row("c1", "s1", "read").await?;
    resource_row("c1", "r1", "own").await?;
    resource_row("c1", "r2", "other").await?;
    policy_row("c1", "p1", "own perm", "resource").await?;
    policy_row("c1", "p2", "shared perm", "scope").await?;
    policy_row("c1", "p3", "role pol", "role").await?;
    policy_row("c1", "p4", "other perm", "resource").await?;
    for (resource, policy) in [("r1", "p1"), ("r1", "p2"), ("r2", "p2"), ("r1", "p3"), ("r2", "p4")] {
        link("resource_policy", ("resource_id", resource), ("policy_id", policy)).await?;
    }
    link("associated_policy", ("policy_id", "p1"), ("associated_policy_id", "p3")).await?;
    link("scope_policy", ("scope_id", "s1"), ("policy_id", "p1")).await?;
    link("resource_scope", ("resource_id", "r1"), ("scope_id", "s1")).await?;
    uri_row("r1", "/own").await?;
    attribute_row("r1", "a1", "k", "v").await?;
    db::table("resource_server_perm_ticket")
        .insert(values! {
            id: "t1", owner: "o", requester: "q", created_timestamp: 1_i64,
            resource_id: "r1", scope_id: "s1", resource_server_id: "c1"
        })
        .await?;

    app.delete(format!("{}/r1", resources_path("c1")))
        .token(&token)
        .await
        .assert_status(204);

    assert_eq!(count_where("resource_server_resource", "id", "r1").await?, 0);
    assert_eq!(
        count_where("resource_server_policy", "id", "p1").await?,
        0,
        "its own permission goes"
    );
    for kept in ["p2", "p3", "p4"] {
        assert_eq!(count_where("resource_server_policy", "id", kept).await?, 1, "{kept}");
    }
    assert_eq!(count_where("associated_policy", "policy_id", "p1").await?, 0);
    assert_eq!(count_where("scope_policy", "policy_id", "p1").await?, 0);
    assert_eq!(count_where("resource_policy", "resource_id", "r1").await?, 0);
    assert_eq!(
        count_where("resource_policy", "policy_id", "p2").await?,
        1,
        "the shared link to r2 stays"
    );
    for table in [
        "resource_uris",
        "resource_attribute",
        "resource_scope",
        "resource_server_perm_ticket",
    ] {
        assert_eq!(count_where(table, "resource_id", "r1").await?, 0, "{table}");
    }
    assert_eq!(count_where("resource_server_resource", "id", "r2").await?, 1);
    assert_eq!(count_where("resource_server_scope", "id", "s1").await?, 1);

    Ok(())
}

#[laravel::test]
async fn invalid_resources_are_400(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    client_row(&acme, "c1").await?;
    client_row(&other, "c9").await?;
    server_row("c1").await?;
    server_row("c9").await?;
    resource_row("c1", "r1", "album").await?;
    scope_row("c9", "s9", "outsider").await?;
    let long = "x".repeat(256);
    let many: Vec<String> = (0..1001).map(|n| format!("/u{n}")).collect();

    let bad = [
        json!([]),
        json!("text"),
        json!(5),
        json!({}),
        json!({"name": null}),
        json!({"name": ""}),
        json!({"name": 5}),
        json!({"name": "a\u{0}b"}),
        json!({"name": long}),
        json!({"name": "x", "type": 5}),
        json!({"name": "x", "type": long}),
        json!({"name": "x", "icon_uri": 5}),
        json!({"name": "x", "displayName": ["a"]}),
        json!({"name": "x", "displayName": "a\u{0}b"}),
        json!({"name": "x", "ownerManagedAccess": "yes"}),
        json!({"name": "x", "uris": "a"}),
        json!({"name": "x", "uris": [5]}),
        json!({"name": "x", "uris": [""]}),
        json!({"name": "x", "uris": [long]}),
        json!({"name": "x", "uris": many}),
        json!({"name": "x", "scopes": "a"}),
        json!({"name": "x", "scopes": [5]}),
        json!({"name": "x", "scopes": [{}]}),
        json!({"name": "x", "scopes": [{"name": ""}]}),
        json!({"name": "x", "scopes": [{"id": 5}]}),
        json!({"name": "x", "scopes": [{"id": "s9"}]}),
        json!({"name": "x", "scopes": [{"id": "%00"}]}),
        json!({"name": "x", "scopes": [{"name": "fresh"}, {"id": "s9"}]}),
        json!({"name": "x", "scopes": [{"name": "fresh"}, {"name": long}]}),
        json!({"name": "x", "attributes": []}),
        json!({"name": "x", "attributes": {"k": "v"}}),
        json!({"name": "x", "attributes": {"k": [5]}}),
        json!({"name": "x", "attributes": {"": ["v"]}}),
        json!({"name": "x", "attributes": {"k": [long]}}),
    ];

    for body in &bad {
        let created = app.post(resources_path("c1")).token(&token).json(body.clone()).await;
        assert_eq!(created.status(), 400, "{body}");
        let updated = app
            .put(format!("{}/r1", resources_path("c1")))
            .token(&token)
            .json(body.clone())
            .await;
        assert_eq!(updated.status(), 400, "{body}");
    }

    for body in [
        json!({"name": "x", "owner": 5}),
        json!({"name": "x", "owner": {"id": 5}}),
        json!({"name": "x", "owner": long}),
        json!({"name": "x", "owner": "a\u{0}b"}),
    ] {
        let created = app.post(resources_path("c1")).token(&token).json(body.clone()).await;
        assert_eq!(created.status(), 400, "{body}");
    }

    for kind in ["application/json", "multipart/form-data; boundary=x"] {
        let body = if kind.starts_with("multipart") { "x" } else { "{" };
        app.post(resources_path("c1"))
            .token(&token)
            .body(body)
            .header("content-type", kind)
            .await
            .assert_status(400);
        app.put(format!("{}/r1", resources_path("c1")))
            .token(&token)
            .body(body)
            .header("content-type", kind)
            .await
            .assert_status(400);
    }

    assert_eq!(
        count_where("resource_server_resource", "resource_server_id", "c1").await?,
        1
    );
    assert_eq!(
        count_where("resource_server_scope", "resource_server_id", "c1").await?,
        0
    );
    let kept = app
        .get(format!("{}/r1", resources_path("c1")))
        .token(&token)
        .await
        .json();
    assert_eq!(kept["name"], "album");

    let edge = app
        .post(resources_path("c1"))
        .token(&token)
        .json(json!({"name": "é".repeat(255), "displayName": "d".repeat(255), "uris": ["u".repeat(255)]}))
        .await;
    edge.assert_status(201);

    Ok(())
}

#[laravel::test]
async fn foreign_clients_servers_and_resources_are_404_on_writes(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    client_row(&acme, "c1").await?;
    client_row(&acme, "c2").await?;
    client_row(&acme, "plain").await?;
    client_row(&other, "c9").await?;
    for client in ["c1", "c2", "c9"] {
        server_row(client).await?;
    }
    resource_row("c1", "r1", "mine").await?;
    resource_row("c2", "r2", "theirs").await?;
    resource_row("c9", "r9", "outsider").await?;
    let long = "x".repeat(4000);
    let body = json!({"name": "x"});

    for client in ["c9", "%00", "missing", long.as_str()] {
        for response in [
            app.post(resources_path(client)).token(&token).json(body.clone()).await,
            app.put(format!("{}/r1", resources_path(client)))
                .token(&token)
                .json(body.clone())
                .await,
            app.delete(format!("{}/r1", resources_path(client))).token(&token).await,
        ] {
            response.assert_status(404);
            assert_eq!(response.json()["errorMessage"], "Client not found.", "{client}");
        }
    }

    for response in [
        app.post(resources_path("plain")).token(&token).json(body.clone()).await,
        app.put(format!("{}/r1", resources_path("plain")))
            .token(&token)
            .json(body.clone())
            .await,
        app.delete(format!("{}/r1", resources_path("plain")))
            .token(&token)
            .await,
    ] {
        response.assert_status(404);
        assert_eq!(response.json()["errorMessage"], "Resource server not found.");
    }

    for resource in ["r2", "r9", "c1", "%00", "missing", long.as_str()] {
        for response in [
            app.put(format!("{}/{resource}", resources_path("c1")))
                .token(&token)
                .json(body.clone())
                .await,
            app.delete(format!("{}/{resource}", resources_path("c1")))
                .token(&token)
                .await,
        ] {
            response.assert_status(404);
            assert_eq!(
                response.json()["errorMessage"],
                "Authorization resource not found.",
                "{resource}"
            );
        }
    }

    let realm = "/admin/realms/missing/clients/c1/authz/resource-server/resource";
    for response in [
        app.post(realm).token(&token).json(body.clone()).await,
        app.put(format!("{realm}/r1")).token(&token).json(body.clone()).await,
        app.delete(format!("{realm}/r1")).token(&token).await,
    ] {
        response.assert_status(404);
        assert_eq!(response.json()["errorMessage"], "Realm not found.");
    }

    for id in ["r1", "r2", "r9"] {
        assert_eq!(count_where("resource_server_resource", "id", id).await?, 1, "{id}");
    }
    assert_eq!(
        app.get(format!("{}/r1", resources_path("c1")))
            .token(&token)
            .await
            .json()["name"],
        "mine"
    );

    for response in [
        app.post(resources_path("c1")).json(body.clone()).await,
        app.put(format!("{}/r1", resources_path("c1"))).json(body).await,
        app.delete(format!("{}/r1", resources_path("c1"))).await,
    ] {
        response.assert_status(401);
    }

    Ok(())
}

#[laravel::test]
async fn deep_lists_repeat_no_scope_over_many_links(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1").await?;
    server_row("c1").await?;
    for scope in 0..11 {
        scope_row("c1", &format!("s{scope:02}"), &format!("scope {scope:02}")).await?;
    }
    for resource in 0..100 {
        let id = format!("r{resource:03}");
        resource_row("c1", &id, &format!("res {resource:03}")).await?;
        for scope in 0..11 {
            link(
                "resource_scope",
                ("resource_id", &id),
                ("scope_id", &format!("s{scope:02}")),
            )
            .await?;
        }
    }

    let listed = app
        .get(format!("{}?deep=true", resources_path("c1")))
        .token(&token)
        .await
        .json();

    let sizes: Vec<usize> = listed
        .as_array()
        .expect("a list")
        .iter()
        .map(|resource| resource["scopes"].as_array().expect("scopes").len())
        .collect();
    assert_eq!(sizes, vec![11; 100]);
    assert_eq!(names_of(&listed[0]["scopes"])[0], "scope 00");

    Ok(())
}

#[laravel::test]
async fn attribute_values_are_capped_per_resource(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1").await?;
    server_row("c1").await?;
    resource_row("c1", "r1", "album").await?;
    let fits: Vec<String> = (0..1000).map(|n| format!("v{n}")).collect();
    let over: Vec<String> = (0..1001).map(|n| format!("v{n}")).collect();
    let spread: Value = (0..11)
        .map(|key| {
            (
                format!("k{key}"),
                json!((0..100).map(|n| format!("v{n}")).collect::<Vec<_>>()),
            )
        })
        .collect::<serde_json::Map<_, _>>()
        .into();

    for attributes in [json!({"k": over}), spread] {
        let body = json!({"name": "x", "attributes": attributes});
        app.post(resources_path("c1"))
            .token(&token)
            .json(body.clone())
            .await
            .assert_status(400);
        app.put(format!("{}/r1", resources_path("c1")))
            .token(&token)
            .json(body)
            .await
            .assert_status(400);
    }

    app.post(resources_path("c1"))
        .token(&token)
        .json(json!({"name": "x", "attributes": {"k": fits}}))
        .await
        .assert_status(201);
    assert_eq!(
        count_where("resource_server_resource", "resource_server_id", "c1").await?,
        2
    );

    Ok(())
}
