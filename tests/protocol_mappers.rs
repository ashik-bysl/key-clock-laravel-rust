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

async fn scope_row(realm: &Realm, id: &str, name: &str, protocol: &str) -> laravel::Result<ClientScope> {
    create!(ClientScope {
        id: id,
        name: name,
        realm_id: realm.id.clone(),
        protocol: protocol
    })
    .await
}

async fn mapper(owner_column: &str, owner: &str, id: &str, name: &str, protocol: &str) -> laravel::Result<()> {
    db::table("protocol_mapper")
        .insert(values! {
            id: id,
            name: name,
            protocol: protocol,
            protocol_mapper_name: "oidc-usermodel-property-mapper"
        })
        .await?;
    db::table("protocol_mapper")
        .filter(db::col("id").eq(id))
        .update(match owner_column {
            "client_id" => values! { client_id: owner },
            _ => values! { client_scope_id: owner },
        })
        .await?;

    Ok(())
}

async fn config(mapper: &str, name: &str, value: &str) -> laravel::Result<()> {
    db::table("protocol_mapper_config")
        .insert(values! { protocol_mapper_id: mapper, name: name, value: value })
        .await?;

    Ok(())
}

fn names(list: &Value) -> Vec<String> {
    list.as_array()
        .expect("a list")
        .iter()
        .map(|mapper| mapper["name"].as_str().expect("a name").to_string())
        .collect()
}

/// Every route family that serves the mappers of one owner: (path prefix, owner id).
const OWNERS: [(&str, &str); 3] = [
    ("/admin/realms/acme/clients/c1", "client"),
    ("/admin/realms/acme/client-scopes/s1", "scope"),
    ("/admin/realms/acme/client-templates/s1", "alias"),
];

#[laravel::test]
async fn protocol_mapper_routes_require_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    for (prefix, _) in OWNERS {
        for path in [
            format!("{prefix}/protocol-mappers/models"),
            format!("{prefix}/protocol-mappers/models/m1"),
            format!("{prefix}/protocol-mappers/protocol/saml"),
        ] {
            app.get(path).await.assert_status(401);
        }
    }

    Ok(())
}

#[laravel::test]
async fn an_admin_lists_protocol_mappers(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1", Some("openid-connect")).await?;
    scope_row(&acme, "s1", "profile", "openid-connect").await?;
    mapper("client_id", "c1", "m2", "zeta", "openid-connect").await?;
    mapper("client_id", "c1", "m1", "alpha", "openid-connect").await?;
    mapper("client_scope_id", "s1", "m3", "beta", "openid-connect").await?;
    config("m1", "claim.name", "email").await?;

    for (prefix, kind) in OWNERS {
        let response = app.get(format!("{prefix}/protocol-mappers/models")).token(&token).await;
        response.assert_status(200);
        let list = response.json();

        if kind == "client" {
            assert_eq!(names(&list), ["alpha", "zeta"]);
            assert_eq!(
                list[0],
                json!({
                    "id": "m1",
                    "name": "alpha",
                    "protocol": "openid-connect",
                    "protocolMapper": "oidc-usermodel-property-mapper",
                    "consentRequired": false,
                    "config": {"claim.name": "email"}
                })
            );
            assert_eq!(list[1]["config"], json!({}));
        } else {
            assert_eq!(names(&list), ["beta"]);
        }
    }

    scope_row(&acme, "s2", "empty", "openid-connect").await?;
    let empty = app
        .get("/admin/realms/acme/client-scopes/s2/protocol-mappers/models")
        .token(&token)
        .await;
    empty.assert_status(200);
    assert_eq!(empty.json(), json!([]));

    let scope = app
        .get("/admin/realms/acme/client-scopes/s1")
        .token(&token)
        .await
        .json();
    assert_eq!(scope["protocolMappers"][0]["name"], "beta");

    Ok(())
}

#[laravel::test]
async fn an_admin_gets_a_protocol_mapper(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1", None).await?;
    scope_row(&acme, "s1", "profile", "saml").await?;
    mapper("client_id", "c1", "m1", "alpha", "openid-connect").await?;
    mapper("client_scope_id", "s1", "m2", "beta", "saml").await?;
    config("m2", "attribute.name", "mail").await?;

    let shown = app
        .get("/admin/realms/acme/clients/c1/protocol-mappers/models/m1")
        .token(&token)
        .await;
    shown.assert_status(200);
    assert_eq!(shown.json()["name"], "alpha");

    for family in ["client-scopes", "client-templates"] {
        let shown = app
            .get(format!("/admin/realms/acme/{family}/s1/protocol-mappers/models/m2"))
            .token(&token)
            .await;
        shown.assert_status(200);
        assert_eq!(shown.json()["config"], json!({"attribute.name": "mail"}));
        assert_eq!(shown.json()["protocol"], "saml");
    }

    Ok(())
}

#[laravel::test]
async fn a_mapper_of_another_owner_is_not_reachable(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    client_row(&acme, "c1", Some("openid-connect")).await?;
    client_row(&acme, "c2", Some("openid-connect")).await?;
    client_row(&other, "c9", Some("openid-connect")).await?;
    scope_row(&acme, "s1", "profile", "openid-connect").await?;
    mapper("client_id", "c2", "m1", "alpha", "openid-connect").await?;
    mapper("client_scope_id", "s1", "m2", "beta", "openid-connect").await?;
    mapper("client_id", "c9", "m9", "outsider", "openid-connect").await?;

    for path in [
        "/admin/realms/acme/clients/c1/protocol-mappers/models/m1",
        "/admin/realms/acme/clients/c1/protocol-mappers/models/m2",
        "/admin/realms/acme/clients/c2/protocol-mappers/models/m2",
        "/admin/realms/acme/clients/c2/protocol-mappers/models/m9",
        "/admin/realms/acme/client-scopes/s1/protocol-mappers/models/m1",
        "/admin/realms/acme/client-templates/s1/protocol-mappers/models/m1",
        "/admin/realms/acme/client-scopes/s1/protocol-mappers/models/missing",
        "/admin/realms/acme/client-scopes/s1/protocol-mappers/models/%00",
    ] {
        let response = app.get(path).token(&token).await;
        response.assert_status(404);
        assert_eq!(response.json()["errorMessage"], "Protocol mapper not found.", "{path}");
    }

    for (path, message) in [
        (
            "/admin/realms/acme/clients/c9/protocol-mappers/models",
            "Client not found.",
        ),
        (
            "/admin/realms/acme/clients/s1/protocol-mappers/models",
            "Client not found.",
        ),
        (
            "/admin/realms/acme/clients/%00/protocol-mappers/models",
            "Client not found.",
        ),
        (
            "/admin/realms/acme/client-scopes/c1/protocol-mappers/models",
            "Client scope not found.",
        ),
        (
            "/admin/realms/acme/client-templates/s9/protocol-mappers/protocol/saml",
            "Client scope not found.",
        ),
        (
            "/admin/realms/missing/clients/c1/protocol-mappers/models",
            "Realm not found.",
        ),
    ] {
        let response = app.get(path).token(&token).await;
        response.assert_status(404);
        assert_eq!(response.json()["errorMessage"], message, "{path}");
    }

    Ok(())
}

#[laravel::test]
async fn mappers_are_listed_by_protocol(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1", Some("openid-connect")).await?;
    scope_row(&acme, "s1", "profile", "openid-connect").await?;
    for (owner, column) in [("c1", "client_id"), ("s1", "client_scope_id")] {
        mapper(column, owner, &format!("{owner}-a"), "b-oidc", "openid-connect").await?;
        mapper(column, owner, &format!("{owner}-b"), "a-oidc", "openid-connect").await?;
        mapper(column, owner, &format!("{owner}-c"), "c-saml", "saml").await?;
    }

    for (prefix, _) in OWNERS {
        let oidc = app
            .get(format!("{prefix}/protocol-mappers/protocol/openid-connect"))
            .token(&token)
            .await;
        oidc.assert_status(200);
        assert_eq!(names(&oidc.json()), ["a-oidc", "b-oidc"]);

        let saml = app
            .get(format!("{prefix}/protocol-mappers/protocol/saml"))
            .token(&token)
            .await;
        assert_eq!(names(&saml.json()), ["c-saml"]);

        let unknown = app
            .get(format!("{prefix}/protocol-mappers/protocol/ldap"))
            .token(&token)
            .await;
        unknown.assert_status(200);
        assert_eq!(unknown.json(), json!([]));

        for odd in ["%00", "a%00b"] {
            let response = app
                .get(format!("{prefix}/protocol-mappers/protocol/{odd}"))
                .token(&token)
                .await;
            response.assert_status(200);
            assert_eq!(response.json(), json!([]));
        }
    }

    Ok(())
}

async fn mapper_count() -> laravel::Result<u64> {
    db::table("protocol_mapper").count().await
}

fn base_mapper(name: &str) -> Value {
    json!({"name": name, "protocolMapper": "oidc-usermodel-property-mapper"})
}

#[laravel::test]
async fn an_admin_creates_a_protocol_mapper(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1", None).await?;
    scope_row(&acme, "s1", "profile", "saml").await?;

    for (prefix, kind) in OWNERS {
        let response = app
            .post(format!("{prefix}/protocol-mappers/models"))
            .token(&token)
            .json(json!({
                "name": format!(" {kind} mapper "),
                "protocolMapper": "oidc-usermodel-property-mapper",
                "id": "ignored",
                "consentRequired": true,
                "unknown": 1,
                "config": {"claim.name": "email", "multivalued": true, "limit": 5}
            }))
            .await;
        response.assert_status(201);
        assert_eq!(response.text(), "");

        let location = response.header("Location").expect("a location");
        let owner = if kind == "client" {
            "clients/c1"
        } else {
            "client-scopes/s1"
        };
        assert!(
            location.contains(&format!("/admin/realms/acme/{owner}/protocol-mappers/models/")),
            "{location}"
        );

        let path = location
            .split_once("/admin/realms")
            .map(|(_, rest)| format!("/admin/realms{rest}"));
        let shown = app.get(path.expect("a path")).token(&token).await;
        shown.assert_status(200);
        let body = shown.json();
        assert_ne!(body["id"], "ignored");
        assert_eq!(body["name"], format!("{kind} mapper"));
        assert_eq!(
            body["protocol"],
            if kind == "client" { "openid-connect" } else { "saml" }
        );
        assert_eq!(body["consentRequired"], false);
        assert_eq!(
            body["config"],
            json!({"claim.name": "email", "multivalued": "true", "limit": "5"})
        );
    }

    Ok(())
}

#[laravel::test]
async fn names_are_unique_per_owner(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1", Some("openid-connect")).await?;
    client_row(&acme, "c2", Some("openid-connect")).await?;
    scope_row(&acme, "s1", "profile", "openid-connect").await?;
    mapper("client_id", "c1", "m1", "alpha", "openid-connect").await?;

    let taken = app
        .post("/admin/realms/acme/clients/c1/protocol-mappers/models")
        .token(&token)
        .json(base_mapper("alpha"))
        .await;
    taken.assert_status(409);
    assert_eq!(taken.json()["errorMessage"], "Protocol mapper exists with same name.");

    app.post("/admin/realms/acme/clients/c1/protocol-mappers/models")
        .token(&token)
        .json(base_mapper(" alpha "))
        .await
        .assert_status(409);

    for (path, name) in [
        ("/admin/realms/acme/clients/c1/protocol-mappers/models", "Alpha"),
        ("/admin/realms/acme/clients/c2/protocol-mappers/models", "alpha"),
        ("/admin/realms/acme/client-scopes/s1/protocol-mappers/models", "alpha"),
        (
            "/admin/realms/acme/client-templates/s1/protocol-mappers/models",
            "ünï cödé",
        ),
    ] {
        app.post(path)
            .token(&token)
            .json(base_mapper(name))
            .await
            .assert_status(201);
    }

    let before = mapper_count().await?;

    for body in [
        json!([base_mapper("alpha")]),
        json!([base_mapper("fresh"), base_mapper("alpha")]),
        json!([base_mapper("twice"), base_mapper(" twice ")]),
    ] {
        let response = app
            .post("/admin/realms/acme/clients/c1/protocol-mappers/add-models")
            .token(&token)
            .json(body.clone())
            .await;
        assert_eq!(response.status(), 409, "{body}");
    }

    app.post("/admin/realms/acme/client-scopes/s1/protocol-mappers/add-models")
        .token(&token)
        .json(json!([base_mapper("alpha")]))
        .await
        .assert_status(409);
    assert_eq!(mapper_count().await?, before);

    Ok(())
}

#[laravel::test]
async fn a_mapper_must_match_the_protocol_of_its_owner(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1", Some("openid-connect")).await?;
    client_row(&acme, "c2", None).await?;
    client_row(&acme, "c3", Some("saml")).await?;
    scope_row(&acme, "s1", "profile", "saml").await?;

    for (path, protocol, status, message) in [
        ("/clients/c1", "saml", 400, "Protocol does not match the owner."),
        ("/clients/c1", "ldap", 400, "Unknown protocol."),
        ("/clients/c1", "openid-connect", 201, ""),
        ("/clients/c2", "saml", 400, "Protocol does not match the owner."),
        ("/clients/c2", "openid-connect", 201, ""),
        (
            "/clients/c3",
            "openid-connect",
            400,
            "Protocol does not match the owner.",
        ),
        ("/clients/c3", "saml", 201, ""),
        (
            "/client-scopes/s1",
            "openid-connect",
            400,
            "Protocol does not match the owner.",
        ),
        (
            "/client-templates/s1",
            "openid-connect",
            400,
            "Protocol does not match the owner.",
        ),
        ("/client-scopes/s1", "saml", 201, ""),
    ] {
        let mut body = base_mapper("m");
        body["protocol"] = json!(protocol);
        let response = app
            .post(format!("/admin/realms/acme{path}/protocol-mappers/models"))
            .token(&token)
            .json(body)
            .await;
        assert_eq!(response.status(), status, "{path} {protocol}");

        if status == 400 {
            assert_eq!(response.json()["errorMessage"], message, "{path} {protocol}");
        }
    }

    let mut mismatch = base_mapper("bulk");
    mismatch["protocol"] = json!("saml");
    app.post("/admin/realms/acme/clients/c1/protocol-mappers/add-models")
        .token(&token)
        .json(json!([mismatch]))
        .await
        .assert_status(400);

    let list = app
        .get("/admin/realms/acme/clients/c2/protocol-mappers/models")
        .token(&token)
        .await
        .json();
    assert_eq!(list[0]["protocol"], "openid-connect");

    Ok(())
}

#[laravel::test]
async fn invalid_mappers_are_400(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1", Some("openid-connect")).await?;
    let long = "x".repeat(256);
    let many: serde_json::Map<String, Value> = (0..201).map(|n| (format!("a{n}"), json!("v"))).collect();
    let with = |key: &str, value: Value| {
        let mut body = base_mapper("ok");
        body[key] = value;
        body
    };

    let bad_single = [
        json!([]),
        json!("mapper"),
        json!({}),
        json!({"protocolMapper": "x"}),
        json!({"name": "ok"}),
        with("name", json!(null)),
        with("name", json!("")),
        with("name", json!("   ")),
        with("name", json!(5)),
        with("name", json!(long)),
        with("name", json!("bad\u{0}name")),
        with("name", json!("bad\nname")),
        with("protocolMapper", json!(null)),
        with("protocolMapper", json!("")),
        with("protocolMapper", json!(5)),
        with("protocolMapper", json!(long)),
        with("protocolMapper", json!("a\u{0}")),
        with("protocol", json!(5)),
        with("protocol", json!("ldap")),
        with("protocol", json!("saml")),
        with("config", json!([])),
        with("config", json!("x")),
        with("config", json!({"": "v"})),
        with("config", json!({"a": null})),
        with("config", json!({"a": ["x"]})),
        with("config", json!({"a": {"x": 1}})),
        with("config", json!({"a": "x".repeat(2049)})),
        with("config", json!({"a\u{0}": "v"})),
        with("config", json!({"a": "v\u{0}"})),
        with("config", json!(many)),
    ];

    for body in &bad_single {
        let response = app
            .post("/admin/realms/acme/clients/c1/protocol-mappers/models")
            .token(&token)
            .json(body.clone())
            .await;
        assert_eq!(response.status(), 400, "{body}");
    }

    let hundred_and_one: Vec<Value> = (0..101).map(|n| base_mapper(&format!("m{n}"))).collect();
    let mut bad_bulk = vec![
        json!({}),
        json!("mapper"),
        json!(null),
        json!([1]),
        json!([null]),
        json!([base_mapper("fine"), {"name": "no mapper"}]),
        json!(hundred_and_one),
    ];
    bad_bulk.extend(bad_single.iter().skip(2).map(|body| json!([base_mapper("fine"), body])));

    for body in &bad_bulk {
        let response = app
            .post("/admin/realms/acme/clients/c1/protocol-mappers/add-models")
            .token(&token)
            .json(body.clone())
            .await;
        assert_eq!(response.status(), 400, "{body}");
    }

    for path in ["models", "add-models"] {
        app.post(format!("/admin/realms/acme/clients/c1/protocol-mappers/{path}"))
            .token(&token)
            .body("{")
            .await
            .assert_status(400);
        app.post(format!("/admin/realms/acme/clients/c1/protocol-mappers/{path}"))
            .token(&token)
            .await
            .assert_status(400);
    }

    assert_eq!(mapper_count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn a_bulk_create_adds_every_mapper(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1", Some("openid-connect")).await?;
    scope_row(&acme, "s1", "profile", "saml").await?;

    let mut with_config = base_mapper("second");
    with_config["config"] = json!({"claim.name": "mail"});
    app.post("/admin/realms/acme/clients/c1/protocol-mappers/add-models")
        .token(&token)
        .json(json!([base_mapper("first"), with_config]))
        .await
        .assert_status(204);

    let list = app
        .get("/admin/realms/acme/clients/c1/protocol-mappers/models")
        .token(&token)
        .await
        .json();
    assert_eq!(names(&list), ["first", "second"]);
    assert_eq!(list[1]["config"], json!({"claim.name": "mail"}));

    for family in ["client-scopes", "client-templates"] {
        let mut body = base_mapper(&format!("{family} one"));
        body["protocol"] = json!("saml");
        app.post(format!("/admin/realms/acme/{family}/s1/protocol-mappers/add-models"))
            .token(&token)
            .json(json!([body]))
            .await
            .assert_status(204);
    }

    app.post("/admin/realms/acme/client-scopes/s1/protocol-mappers/add-models")
        .token(&token)
        .json(json!([]))
        .await
        .assert_status(204);
    let scope = app
        .get("/admin/realms/acme/client-scopes/s1/protocol-mappers/models")
        .token(&token)
        .await
        .json();
    assert_eq!(scope.as_array().expect("a list").len(), 2);

    Ok(())
}

#[laravel::test]
async fn a_bulk_create_is_all_or_nothing(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1", Some("openid-connect")).await?;
    mapper("client_id", "c1", "m1", "taken", "openid-connect").await?;

    for (body, status) in [
        (
            json!([base_mapper("one"), base_mapper("two"), base_mapper("taken")]),
            409,
        ),
        (json!([base_mapper("one"), base_mapper("one")]), 409),
        (json!([base_mapper("one"), {"name": "two"}]), 400),
    ] {
        let response = app
            .post("/admin/realms/acme/clients/c1/protocol-mappers/add-models")
            .token(&token)
            .json(body.clone())
            .await;
        assert_eq!(response.status(), status, "{body}");
    }

    assert_eq!(mapper_count().await?, 1);
    assert_eq!(rows_in("protocol_mapper_config").await?, 0);

    Ok(())
}

async fn rows_in(table: &str) -> laravel::Result<u64> {
    db::table(table).count().await
}

#[laravel::test]
async fn creating_a_mapper_needs_a_token_and_a_known_owner(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    client_row(&acme, "c1", Some("openid-connect")).await?;
    client_row(&other, "c9", Some("openid-connect")).await?;
    scope_row(&acme, "s1", "profile", "openid-connect").await?;

    for (prefix, _) in OWNERS {
        for path in ["models", "add-models"] {
            let body = if path == "models" {
                base_mapper("x")
            } else {
                json!([base_mapper("x")])
            };
            app.post(format!("{prefix}/protocol-mappers/{path}"))
                .json(body)
                .await
                .assert_status(401);
        }
    }

    for (path, message) in [
        ("/admin/realms/acme/clients/c9", "Client not found."),
        ("/admin/realms/acme/clients/s1", "Client not found."),
        ("/admin/realms/acme/clients/%00", "Client not found."),
        ("/admin/realms/acme/client-scopes/c1", "Client scope not found."),
        ("/admin/realms/acme/client-templates/missing", "Client scope not found."),
        ("/admin/realms/missing/clients/c1", "Realm not found."),
    ] {
        for (suffix, body) in [("models", base_mapper("x")), ("add-models", json!([base_mapper("x")]))] {
            let response = app
                .post(format!("{path}/protocol-mappers/{suffix}"))
                .token(&token)
                .json(body)
                .await;
            response.assert_status(404);
            assert_eq!(response.json()["errorMessage"], message, "{path}");
        }
    }

    assert_eq!(mapper_count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn an_admin_updates_a_protocol_mapper(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1", Some("openid-connect")).await?;
    scope_row(&acme, "s1", "profile", "saml").await?;
    mapper("client_id", "c1", "m1", "alpha", "openid-connect").await?;
    mapper("client_scope_id", "s1", "m2", "beta", "saml").await?;
    config("m1", "claim.name", "email").await?;

    app.put("/admin/realms/acme/clients/c1/protocol-mappers/models/m1")
        .token(&token)
        .json(json!({"name": " renamed ", "protocolMapper": "oidc-hardcoded-claim-mapper", "protocol": "openid-connect", "id": "ignored"}))
        .await
        .assert_status(204);
    let body = app
        .get("/admin/realms/acme/clients/c1/protocol-mappers/models/m1")
        .token(&token)
        .await
        .json();
    assert_eq!(body["id"], "m1");
    assert_eq!(body["name"], "renamed");
    assert_eq!(body["protocolMapper"], "oidc-hardcoded-claim-mapper");
    assert_eq!(body["config"], json!({"claim.name": "email"}));

    for (family, name) in [("client-scopes", "from scope"), ("client-templates", "from alias")] {
        app.put(format!("/admin/realms/acme/{family}/s1/protocol-mappers/models/m2"))
            .token(&token)
            .json(json!({"name": name}))
            .await
            .assert_status(204);
        let body = app
            .get(format!("/admin/realms/acme/{family}/s1/protocol-mappers/models/m2"))
            .token(&token)
            .await
            .json();
        assert_eq!(body["name"], name);
        assert_eq!(body["protocol"], "saml");
    }

    app.put("/admin/realms/acme/clients/c1/protocol-mappers/models/m1")
        .token(&token)
        .json(json!({}))
        .await
        .assert_status(204);
    app.put("/admin/realms/acme/clients/c1/protocol-mappers/models/m1")
        .json(json!({"name": "x"}))
        .await
        .assert_status(401);

    Ok(())
}

#[laravel::test]
async fn config_is_replaced_as_a_whole(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1", Some("openid-connect")).await?;
    mapper("client_id", "c1", "m1", "alpha", "openid-connect").await?;
    config("m1", "a", "1").await?;
    config("m1", "b", "2").await?;
    let path = "/admin/realms/acme/clients/c1/protocol-mappers/models/m1";

    app.put(path)
        .token(&token)
        .json(json!({"name": "alpha"}))
        .await
        .assert_status(204);
    assert_eq!(
        app.get(path).token(&token).await.json()["config"],
        json!({"a": "1", "b": "2"})
    );

    app.put(path)
        .token(&token)
        .json(json!({"config": {"c": 3, "d": true}}))
        .await
        .assert_status(204);
    assert_eq!(
        app.get(path).token(&token).await.json()["config"],
        json!({"c": "3", "d": "true"})
    );

    app.put(path)
        .token(&token)
        .json(json!({"config": {}}))
        .await
        .assert_status(204);
    assert_eq!(app.get(path).token(&token).await.json()["config"], json!({}));

    Ok(())
}

#[laravel::test]
async fn names_are_unique_per_owner_on_rename(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1", Some("openid-connect")).await?;
    client_row(&acme, "c2", Some("openid-connect")).await?;
    mapper("client_id", "c1", "m1", "alpha", "openid-connect").await?;
    mapper("client_id", "c1", "m2", "beta", "openid-connect").await?;
    mapper("client_id", "c2", "m3", "gamma", "openid-connect").await?;
    let path = "/admin/realms/acme/clients/c1/protocol-mappers/models/m2";

    let taken = app.put(path).token(&token).json(json!({"name": " alpha "})).await;
    taken.assert_status(409);
    assert_eq!(taken.json()["errorMessage"], "Protocol mapper exists with same name.");

    for name in ["beta", "gamma", "Alpha"] {
        app.put(path)
            .token(&token)
            .json(json!({"name": name}))
            .await
            .assert_status(204);
    }

    let list = app
        .get("/admin/realms/acme/clients/c1/protocol-mappers/models")
        .token(&token)
        .await
        .json();
    let mut found = names(&list);
    found.sort();
    assert_eq!(found, ["Alpha", "alpha"]);
    assert_eq!(list.as_array().expect("a list").len(), 2);

    Ok(())
}

#[laravel::test]
async fn a_mapper_of_another_owner_cannot_be_changed(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    client_row(&acme, "c1", Some("openid-connect")).await?;
    client_row(&acme, "c2", Some("openid-connect")).await?;
    client_row(&other, "c9", Some("openid-connect")).await?;
    scope_row(&acme, "s1", "profile", "openid-connect").await?;
    mapper("client_id", "c2", "m1", "alpha", "openid-connect").await?;
    mapper("client_scope_id", "s1", "m2", "beta", "openid-connect").await?;
    mapper("client_id", "c9", "m9", "outsider", "openid-connect").await?;
    let long = "x".repeat(4000);

    for path in [
        "/admin/realms/acme/clients/c1/protocol-mappers/models/m1".to_string(),
        "/admin/realms/acme/clients/c1/protocol-mappers/models/m2".to_string(),
        "/admin/realms/acme/clients/c2/protocol-mappers/models/m2".to_string(),
        "/admin/realms/acme/clients/c2/protocol-mappers/models/m9".to_string(),
        "/admin/realms/acme/client-scopes/s1/protocol-mappers/models/m1".to_string(),
        "/admin/realms/acme/client-templates/s1/protocol-mappers/models/m1".to_string(),
        "/admin/realms/acme/client-scopes/s1/protocol-mappers/models/missing".to_string(),
        "/admin/realms/acme/client-scopes/s1/protocol-mappers/models/%00".to_string(),
        format!("/admin/realms/acme/clients/c1/protocol-mappers/models/{long}"),
    ] {
        let put = app
            .put(path.clone())
            .token(&token)
            .json(json!({"name": "changed"}))
            .await;
        put.assert_status(404);
        assert_eq!(put.json()["errorMessage"], "Protocol mapper not found.", "{path}");
        app.delete(path).token(&token).await.assert_status(404);
    }

    for path in [
        "/admin/realms/acme/clients/c9/protocol-mappers/models/m9",
        "/admin/realms/acme/clients/s1/protocol-mappers/models/m2",
        "/admin/realms/acme/client-scopes/c1/protocol-mappers/models/m1",
        "/admin/realms/missing/clients/c1/protocol-mappers/models/m1",
    ] {
        app.put(path)
            .token(&token)
            .json(json!({"name": "changed"}))
            .await
            .assert_status(404);
        app.delete(path).token(&token).await.assert_status(404);
    }

    assert_eq!(mapper_count().await?, 3);
    let outsider = app
        .get("/admin/realms/other/clients/c9/protocol-mappers/models/m9")
        .token(&token)
        .await;
    assert_eq!(outsider.json()["name"], "outsider");
    let first = app
        .get("/admin/realms/acme/clients/c2/protocol-mappers/models/m1")
        .token(&token)
        .await;
    assert_eq!(first.json()["name"], "alpha");

    Ok(())
}

#[laravel::test]
async fn invalid_mappers_are_400_on_update(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1", Some("openid-connect")).await?;
    mapper("client_id", "c1", "m1", "alpha", "openid-connect").await?;
    config("m1", "a", "1").await?;
    let long = "x".repeat(256);
    let many: serde_json::Map<String, Value> = (0..201).map(|n| (format!("a{n}"), json!("v"))).collect();
    let path = "/admin/realms/acme/clients/c1/protocol-mappers/models/m1";

    for body in [
        json!([]),
        json!("mapper"),
        json!({"name": ""}),
        json!({"name": "   "}),
        json!({"name": 5}),
        json!({"name": long}),
        json!({"name": "bad\u{0}name"}),
        json!({"protocolMapper": ""}),
        json!({"protocolMapper": 5}),
        json!({"protocolMapper": long}),
        json!({"protocol": "ldap"}),
        json!({"protocol": 5}),
        json!({"protocol": "saml"}),
        json!({"config": []}),
        json!({"config": {"": "v"}}),
        json!({"config": {"a": null}}),
        json!({"config": {"a": {"x": 1}}}),
        json!({"config": {"a": "x".repeat(2049)}}),
        json!({"config": many}),
    ] {
        let response = app.put(path).token(&token).json(body.clone()).await;
        assert_eq!(response.status(), 400, "{body}");
    }

    app.put(path).token(&token).body("{").await.assert_status(400);

    let body = app.get(path).token(&token).await.json();
    assert_eq!(body["name"], "alpha");
    assert_eq!(body["config"], json!({"a": "1"}));

    Ok(())
}

#[laravel::test]
async fn an_admin_deletes_a_protocol_mapper(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1", Some("openid-connect")).await?;
    scope_row(&acme, "s1", "profile", "openid-connect").await?;
    mapper("client_id", "c1", "m1", "alpha", "openid-connect").await?;
    mapper("client_scope_id", "s1", "m2", "beta", "openid-connect").await?;
    mapper("client_scope_id", "s1", "m3", "gamma", "openid-connect").await?;
    mapper("client_scope_id", "s1", "m4", "delta", "openid-connect").await?;

    for path in [
        "/admin/realms/acme/clients/c1/protocol-mappers/models/m1",
        "/admin/realms/acme/client-scopes/s1/protocol-mappers/models/m2",
        "/admin/realms/acme/client-templates/s1/protocol-mappers/models/m3",
    ] {
        app.delete(path).token(&token).await.assert_status(204);
        app.get(path).token(&token).await.assert_status(404);
        let again = app.delete(path).token(&token).await;
        again.assert_status(404);
        assert_eq!(again.json()["errorMessage"], "Protocol mapper not found.");
    }

    app.delete("/admin/realms/acme/client-scopes/s1/protocol-mappers/models/m4")
        .await
        .assert_status(401);
    assert_eq!(mapper_count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn deleting_a_mapper_removes_its_rows(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1", Some("openid-connect")).await?;
    scope_row(&acme, "s1", "profile", "openid-connect").await?;
    db::query!("SET CONSTRAINTS ALL DEFERRED").statement().await?;

    for (column, owner, id) in [("client_id", "c1", "m1"), ("client_scope_id", "s1", "m2")] {
        mapper(column, owner, id, id, "openid-connect").await?;
        config(id, "a", "1").await?;
        config(id, "b", "2").await?;
        db::table("client_session_prot_mapper")
            .insert(values! { protocol_mapper_id: id, client_session: format!("session-{id}") })
            .await?;
    }

    app.delete("/admin/realms/acme/clients/c1/protocol-mappers/models/m1")
        .token(&token)
        .await
        .assert_status(204);

    for (table, column) in [
        ("protocol_mapper", "id"),
        ("protocol_mapper_config", "protocol_mapper_id"),
        ("client_session_prot_mapper", "protocol_mapper_id"),
    ] {
        let rows = |id: &'static str| db::table(table).filter(db::col(column).eq(id)).count();
        assert_eq!(rows("m1").await?, 0, "{table} of the deleted mapper");
        assert_eq!(
            rows("m2").await?,
            if table == "protocol_mapper_config" { 2 } else { 1 },
            "{table} of the other mapper"
        );
    }

    app.delete("/admin/realms/acme/client-scopes/s1")
        .token(&token)
        .await
        .assert_status(204);
    app.delete("/admin/realms/acme/clients/c1")
        .token(&token)
        .await
        .assert_status(204);
    assert_eq!(mapper_count().await?, 0);
    assert_eq!(rows_in("protocol_mapper_config").await?, 0);

    Ok(())
}

#[laravel::test]
async fn a_mapper_can_be_saved_after_its_owner_changes_protocol(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "c1", Some("openid-connect")).await?;
    client_row(&acme, "c2", Some("docker-v2")).await?;
    mapper("client_id", "c1", "m1", "alpha", "openid-connect").await?;
    db::table("client")
        .filter(db::col("id").eq("c1"))
        .update(values! { protocol: "saml" })
        .await?;
    let path = "/admin/realms/acme/clients/c1/protocol-mappers/models/m1";

    let mut whole = app.get(path).token(&token).await.json();
    assert_eq!(whole["protocol"], "openid-connect");
    whole["name"] = json!("renamed");
    app.put(path).token(&token).json(whole).await.assert_status(204);
    assert_eq!(app.get(path).token(&token).await.json()["name"], "renamed");

    app.put(path)
        .token(&token)
        .json(json!({"protocol": "saml"}))
        .await
        .assert_status(204);
    app.put(path)
        .token(&token)
        .json(json!({"protocol": "ldap"}))
        .await
        .assert_status(400);

    let created = app
        .post("/admin/realms/acme/clients/c2/protocol-mappers/models")
        .token(&token)
        .json(json!({"name": "docker", "protocolMapper": "x", "protocol": "docker-v2"}))
        .await;
    created.assert_status(201);

    Ok(())
}
