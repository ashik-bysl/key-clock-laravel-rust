use app::actions::auth::seed::seed_admin;
use app::models::{Client, ClientScope, Realm};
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

async fn client_row(realm: &Realm, id: &str, protocol: Option<&str>) -> laravel::Result<Client> {
    create!(Client {
        id: id,
        client_id: format!("client-{id}"),
        realm_id: realm.id.clone(),
        enabled: true,
        protocol: protocol
    })
    .await
}

async fn scope_row(
    realm: &Realm,
    id: &str,
    name: &str,
    protocol: Option<&str>,
    description: Option<&str>,
) -> laravel::Result<ClientScope> {
    create!(ClientScope {
        id: id,
        name: name,
        realm_id: realm.id.clone(),
        protocol: protocol,
        description: description
    })
    .await
}

async fn assign(client: &str, scope: &str, default: bool) -> laravel::Result<()> {
    db::table("client_scope_client")
        .insert(values! { client_id: client, scope_id: scope, default_scope: default })
        .await?;

    Ok(())
}

fn names(list: &Value) -> Vec<String> {
    list.as_array()
        .expect("a list")
        .iter()
        .map(|scope| scope["name"].as_str().expect("a name").to_string())
        .collect()
}

const READS: [&str; 3] = [
    "available-client-scopes",
    "default-client-scopes",
    "optional-client-scopes",
];

#[laravel::test]
async fn client_scope_assignment_routes_require_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    for read in READS {
        app.get(format!("/admin/realms/master/clients/c1/{read}"))
            .await
            .assert_status(401);
    }

    Ok(())
}

#[laravel::test]
async fn an_admin_lists_default_and_optional_scopes(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    client_row(&acme, "c1", Some("openid-connect")).await?;
    client_row(&acme, "c2", Some("openid-connect")).await?;
    client_row(&other, "c9", Some("openid-connect")).await?;
    scope_row(&acme, "s1", "zeta", Some("openid-connect"), Some("last")).await?;
    scope_row(&acme, "s2", "alpha", Some("openid-connect"), None).await?;
    scope_row(&acme, "s3", "beta", Some("saml"), None).await?;
    scope_row(&acme, "s4", "gamma", Some("openid-connect"), None).await?;
    scope_row(&other, "s9", "outsider", Some("openid-connect"), None).await?;
    assign("c1", "s1", true).await?;
    assign("c1", "s2", true).await?;
    assign("c1", "s3", false).await?;
    assign("c2", "s4", true).await?;
    assign("c9", "s9", true).await?;

    let defaults = app
        .get("/admin/realms/acme/clients/c1/default-client-scopes")
        .token(&token)
        .await;
    defaults.assert_status(200);
    let defaults = defaults.json();
    assert_eq!(names(&defaults), ["alpha", "zeta"]);
    assert_eq!(
        defaults[1],
        json!({"id": "s1", "name": "zeta", "protocol": "openid-connect", "description": "last"})
    );
    assert_eq!(
        defaults[0],
        json!({"id": "s2", "name": "alpha", "protocol": "openid-connect"})
    );

    let optional = app
        .get("/admin/realms/acme/clients/c1/optional-client-scopes")
        .token(&token)
        .await;
    optional.assert_status(200);
    assert_eq!(optional.json(), json!([]), "a scope of another protocol is hidden");

    for read in ["default-client-scopes", "optional-client-scopes"] {
        let empty = app
            .get(format!("/admin/realms/acme/clients/c3/{read}"))
            .token(&token)
            .await;
        empty.assert_status(404);
    }

    client_row(&acme, "c3", Some("openid-connect")).await?;
    for read in ["default-client-scopes", "optional-client-scopes"] {
        let empty = app
            .get(format!("/admin/realms/acme/clients/c3/{read}"))
            .token(&token)
            .await;
        empty.assert_status(200);
        assert_eq!(empty.json(), json!([]));
    }

    Ok(())
}

#[laravel::test]
async fn an_admin_lists_available_scopes(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    client_row(&acme, "c1", Some("openid-connect")).await?;
    client_row(&acme, "c2", None).await?;
    client_row(&acme, "c3", Some("saml")).await?;
    scope_row(&acme, "s1", "assigned default", Some("openid-connect"), None).await?;
    scope_row(&acme, "s2", "assigned optional", Some("openid-connect"), None).await?;
    scope_row(&acme, "s3", "free b", Some("openid-connect"), None).await?;
    scope_row(&acme, "s4", "free a", Some("openid-connect"), None).await?;
    scope_row(&acme, "s5", "saml only", Some("saml"), None).await?;
    scope_row(&acme, "s6", "no protocol", None, None).await?;
    scope_row(&other, "s9", "outsider", Some("openid-connect"), None).await?;
    assign("c1", "s1", true).await?;
    assign("c1", "s2", false).await?;
    assign("c2", "s1", true).await?;

    let path = |client: &str| format!("/admin/realms/acme/clients/{client}/available-client-scopes");

    let one = app.get(path("c1")).token(&token).await;
    one.assert_status(200);
    assert_eq!(names(&one.json()), ["free a", "free b", "no protocol"]);

    let none = app.get(path("c2")).token(&token).await.json();
    assert_eq!(names(&none), ["assigned optional", "free a", "free b", "no protocol"]);

    let saml = app.get(path("c3")).token(&token).await.json();
    assert_eq!(names(&saml), ["saml only"]);

    Ok(())
}

#[laravel::test]
async fn foreign_clients_and_scopes_are_404_on_reads(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    client_row(&acme, "c1", Some("openid-connect")).await?;
    client_row(&other, "c9", Some("openid-connect")).await?;
    scope_row(&acme, "s1", "profile", Some("openid-connect"), None).await?;

    for read in READS {
        for id in ["c9", "s1", "%00", "missing"] {
            let response = app
                .get(format!("/admin/realms/acme/clients/{id}/{read}"))
                .token(&token)
                .await;
            response.assert_status(404);
            assert_eq!(response.json()["errorMessage"], "Client not found.", "{id} {read}");
        }

        let missing = app
            .get(format!("/admin/realms/missing/clients/c1/{read}"))
            .token(&token)
            .await;
        missing.assert_status(404);
        assert_eq!(missing.json()["errorMessage"], "Realm not found.");
    }

    Ok(())
}

async fn rows(client: &str, scope: &str) -> laravel::Result<u64> {
    db::table("client_scope_client")
        .filter(db::col("client_id").eq(client))
        .filter(db::col("scope_id").eq(scope))
        .count()
        .await
}

async fn flag_of(client: &str, scope: &str) -> laravel::Result<Option<bool>> {
    let flags: Vec<bool> = db::table("client_scope_client")
        .filter(db::col("client_id").eq(client))
        .filter(db::col("scope_id").eq(scope))
        .pluck("default_scope")
        .await?;

    Ok(flags.first().copied())
}

fn url(client: &str, kind: &str, scope: &str) -> String {
    format!("/admin/realms/acme/clients/{client}/{kind}-client-scopes/{scope}")
}

#[laravel::test]
async fn an_admin_assigns_and_removes_scopes(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1", Some("openid-connect")).await?;
    scope_row(&acme, "s1", "profile", Some("openid-connect"), None).await?;
    scope_row(&acme, "s2", "email", Some("openid-connect"), None).await?;

    let put = app.put(url("c1", "default", "s1")).token(&token).await;
    put.assert_status(204);
    assert_eq!(put.text(), "");
    app.put(url("c1", "optional", "s2"))
        .token(&token)
        .await
        .assert_status(204);
    assert_eq!(flag_of("c1", "s1").await?, Some(true));
    assert_eq!(flag_of("c1", "s2").await?, Some(false));

    let defaults = app
        .get("/admin/realms/acme/clients/c1/default-client-scopes")
        .token(&token)
        .await
        .json();
    assert_eq!(names(&defaults), ["profile"]);
    let optional = app
        .get("/admin/realms/acme/clients/c1/optional-client-scopes")
        .token(&token)
        .await
        .json();
    assert_eq!(names(&optional), ["email"]);
    let available = app
        .get("/admin/realms/acme/clients/c1/available-client-scopes")
        .token(&token)
        .await
        .json();
    assert_eq!(available, json!([]));

    let gone = app.delete(url("c1", "default", "s1")).token(&token).await;
    gone.assert_status(204);
    assert_eq!(gone.text(), "");
    app.delete(url("c1", "optional", "s2"))
        .token(&token)
        .await
        .assert_status(204);
    assert_eq!(rows("c1", "s1").await? + rows("c1", "s2").await?, 0);
    let available = app
        .get("/admin/realms/acme/clients/c1/available-client-scopes")
        .token(&token)
        .await
        .json();
    assert_eq!(names(&available), ["email", "profile"]);

    app.put(url("c1", "default", "s1")).await.assert_status(401);
    app.delete(url("c1", "default", "s1")).await.assert_status(401);

    Ok(())
}

#[laravel::test]
async fn assigning_is_idempotent_and_switches_the_flag(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1", Some("openid-connect")).await?;
    client_row(&acme, "c2", Some("openid-connect")).await?;
    scope_row(&acme, "s1", "profile", Some("openid-connect"), None).await?;
    assign("c2", "s1", true).await?;

    for _ in 0..2 {
        app.put(url("c1", "default", "s1"))
            .token(&token)
            .await
            .assert_status(204);
        assert_eq!(rows("c1", "s1").await?, 1);
        assert_eq!(flag_of("c1", "s1").await?, Some(true));
    }

    app.put(url("c1", "optional", "s1"))
        .token(&token)
        .await
        .assert_status(204);
    assert_eq!(rows("c1", "s1").await?, 1);
    assert_eq!(flag_of("c1", "s1").await?, Some(false));
    let defaults = app
        .get("/admin/realms/acme/clients/c1/default-client-scopes")
        .token(&token)
        .await
        .json();
    assert_eq!(defaults, json!([]));

    app.put(url("c1", "default", "s1"))
        .token(&token)
        .await
        .assert_status(204);
    assert_eq!(rows("c1", "s1").await?, 1);
    assert_eq!(flag_of("c1", "s1").await?, Some(true));
    assert_eq!(flag_of("c2", "s1").await?, Some(true), "another client is untouched");

    Ok(())
}

#[laravel::test]
async fn scopes_must_match_the_protocol_of_the_client(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "oidc", Some("openid-connect")).await?;
    client_row(&acme, "plain", None).await?;
    client_row(&acme, "saml", Some("saml")).await?;
    scope_row(&acme, "so", "oidc scope", Some("openid-connect"), None).await?;
    scope_row(&acme, "sn", "no protocol", None, None).await?;
    scope_row(&acme, "ss", "saml scope", Some("saml"), None).await?;

    for (client, scope, status) in [
        ("oidc", "so", 204),
        ("oidc", "sn", 204),
        ("oidc", "ss", 400),
        ("plain", "so", 204),
        ("plain", "ss", 400),
        ("saml", "ss", 204),
        ("saml", "so", 400),
        ("saml", "sn", 400),
    ] {
        for kind in ["default", "optional"] {
            let response = app.put(url(client, kind, scope)).token(&token).await;
            assert_eq!(response.status(), status, "{client} {kind} {scope}");

            if status == 400 {
                assert_eq!(response.json()["errorMessage"], "Protocol does not match the client.");
                assert_eq!(rows(client, scope).await?, 0);
            }
        }
    }

    let available = app
        .get("/admin/realms/acme/clients/saml/available-client-scopes")
        .token(&token)
        .await
        .json();
    assert_eq!(available, json!([]));

    Ok(())
}

#[laravel::test]
async fn removing_follows_the_route_flag(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1", Some("openid-connect")).await?;
    scope_row(&acme, "s1", "profile", Some("openid-connect"), None).await?;
    scope_row(&acme, "s2", "email", Some("openid-connect"), None).await?;
    assign("c1", "s1", true).await?;

    let wrong = app.delete(url("c1", "optional", "s1")).token(&token).await;
    wrong.assert_status(404);
    assert_eq!(wrong.json()["errorMessage"], "Client scope not assigned.");
    assert_eq!(flag_of("c1", "s1").await?, Some(true));

    let unassigned = app.delete(url("c1", "default", "s2")).token(&token).await;
    unassigned.assert_status(404);
    assert_eq!(unassigned.json()["errorMessage"], "Client scope not assigned.");

    let unknown = app.delete(url("c1", "default", "nope")).token(&token).await;
    unknown.assert_status(404);
    assert_eq!(unknown.json()["errorMessage"], "Client scope not found.");

    app.delete(url("c1", "default", "s1"))
        .token(&token)
        .await
        .assert_status(204);
    app.delete(url("c1", "default", "s1"))
        .token(&token)
        .await
        .assert_status(404);
    assert_eq!(rows("c1", "s1").await?, 0);

    Ok(())
}

#[laravel::test]
async fn foreign_clients_and_scopes_are_404_on_writes(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    client_row(&acme, "c1", Some("openid-connect")).await?;
    client_row(&other, "c9", Some("openid-connect")).await?;
    scope_row(&acme, "s1", "profile", Some("openid-connect"), None).await?;
    scope_row(&other, "s9", "outsider", Some("openid-connect"), None).await?;
    assign("c9", "s9", true).await?;
    let long = "x".repeat(4000);

    for kind in ["default", "optional"] {
        for scope in ["s9", "c1", "%00", "missing", long.as_str()] {
            for response in [
                app.put(url("c1", kind, scope)).token(&token).await,
                app.delete(url("c1", kind, scope)).token(&token).await,
            ] {
                response.assert_status(404);
                assert_eq!(
                    response.json()["errorMessage"],
                    "Client scope not found.",
                    "{kind} {scope}"
                );
            }
        }

        for client in ["c9", "s1", "%00", "missing"] {
            for response in [
                app.put(url(client, kind, "s1")).token(&token).await,
                app.delete(url(client, kind, "s1")).token(&token).await,
            ] {
                response.assert_status(404);
                assert_eq!(response.json()["errorMessage"], "Client not found.", "{kind} {client}");
            }
        }

        let missing = app
            .put(format!("/admin/realms/missing/clients/c1/{kind}-client-scopes/s1"))
            .token(&token)
            .await;
        missing.assert_status(404);
        assert_eq!(missing.json()["errorMessage"], "Realm not found.");
    }

    assert_eq!(rows("c1", "s1").await?, 0);
    assert_eq!(rows("c9", "s9").await?, 1);
    assert_eq!(rows("c1", "s9").await?, 0);

    Ok(())
}

#[laravel::test]
async fn deleting_a_scope_or_a_client_removes_assignments(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1", Some("openid-connect")).await?;
    client_row(&acme, "c2", Some("openid-connect")).await?;
    scope_row(&acme, "s1", "profile", Some("openid-connect"), None).await?;
    scope_row(&acme, "s2", "email", Some("openid-connect"), None).await?;
    for client in ["c1", "c2"] {
        app.put(url(client, "default", "s1"))
            .token(&token)
            .await
            .assert_status(204);
        app.put(url(client, "optional", "s2"))
            .token(&token)
            .await
            .assert_status(204);
    }

    app.delete("/admin/realms/acme/clients/c1")
        .token(&token)
        .await
        .assert_status(204);
    assert_eq!(rows("c1", "s1").await? + rows("c1", "s2").await?, 0);
    assert_eq!(rows("c2", "s1").await?, 1, "another client keeps its assignment");

    app.delete("/admin/realms/acme/client-scopes/s1")
        .token(&token)
        .await
        .assert_status(204);
    assert_eq!(rows("c2", "s1").await?, 0);
    assert_eq!(rows("c2", "s2").await?, 1, "another scope keeps its assignment");

    Ok(())
}

#[laravel::test]
async fn assignments_of_another_protocol_are_hidden_after_a_protocol_change(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1", Some("openid-connect")).await?;
    scope_row(&acme, "s1", "profile", Some("openid-connect"), None).await?;
    scope_row(&acme, "s2", "email", Some("openid-connect"), None).await?;
    app.put(url("c1", "default", "s1"))
        .token(&token)
        .await
        .assert_status(204);
    app.put(url("c1", "optional", "s2"))
        .token(&token)
        .await
        .assert_status(204);

    let client = "/admin/realms/acme/clients/c1";
    app.put(client)
        .token(&token)
        .json(json!({"protocol": "saml"}))
        .await
        .assert_status(204);

    for kind in ["default", "optional", "available"] {
        let list = app.get(format!("{client}/{kind}-client-scopes")).token(&token).await;
        list.assert_status(200);
        assert_eq!(list.json(), json!([]), "{kind}");
    }
    assert_eq!(rows("c1", "s1").await? + rows("c1", "s2").await?, 2, "the rows stay");

    app.put(client)
        .token(&token)
        .json(json!({"protocol": "openid-connect"}))
        .await
        .assert_status(204);
    let back = app
        .get(format!("{client}/default-client-scopes"))
        .token(&token)
        .await
        .json();
    assert_eq!(names(&back), ["profile"]);

    Ok(())
}

#[laravel::test]
async fn all_three_lists_sort_names_the_same_way(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1", Some("openid-connect")).await?;
    client_row(&acme, "c2", Some("openid-connect")).await?;
    for (id, name) in [("s1", "Zeta"), ("s2", "alpha"), ("s3", "b_x"), ("s4", "ba")] {
        scope_row(&acme, id, name, Some("openid-connect"), None).await?;
        assign("c1", id, true).await?;
    }

    let defaults = names(
        &app.get("/admin/realms/acme/clients/c1/default-client-scopes")
            .token(&token)
            .await
            .json(),
    );
    let available = names(
        &app.get("/admin/realms/acme/clients/c2/available-client-scopes")
            .token(&token)
            .await
            .json(),
    );
    assert_eq!(defaults, available);

    Ok(())
}
