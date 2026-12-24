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
