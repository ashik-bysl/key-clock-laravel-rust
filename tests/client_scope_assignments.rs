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
    assert_eq!(names(&optional.json()), ["beta"]);
    assert_eq!(optional.json()[0]["protocol"], "saml");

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
