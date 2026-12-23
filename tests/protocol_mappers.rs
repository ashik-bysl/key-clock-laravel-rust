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
    }

    Ok(())
}
