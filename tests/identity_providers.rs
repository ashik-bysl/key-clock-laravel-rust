use app::actions::auth::seed::seed_admin;
use app::models::{IdentityProvider, Realm};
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

async fn provider_row(
    realm: &Realm,
    id: &str,
    alias: &str,
    provider_id: &str,
    display_name: Option<&str>,
) -> laravel::Result<IdentityProvider> {
    create!(IdentityProvider {
        internal_id: id,
        enabled: true,
        provider_alias: alias,
        provider_id: provider_id,
        realm_id: realm.id.clone(),
        provider_display_name: display_name
    })
    .await
}

async fn provider_config(id: &str, name: &str, value: &str) -> laravel::Result<()> {
    db::table("identity_provider_config")
        .insert(values! { identity_provider_id: id, name: name, value: value })
        .await?;

    Ok(())
}

fn aliases(list: &Value) -> Vec<String> {
    list.as_array()
        .expect("a list")
        .iter()
        .map(|provider| provider["alias"].as_str().expect("an alias").to_string())
        .collect()
}

const BASE: &str = "/admin/realms/acme/identity-provider/instances";

#[laravel::test]
async fn identity_provider_routes_require_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.get("/admin/realms/master/identity-provider/instances")
        .await
        .assert_status(401);
    app.get("/admin/realms/master/identity-provider/instances/google")
        .await
        .assert_status(401);

    Ok(())
}

#[laravel::test]
async fn an_admin_lists_identity_providers(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    provider_row(&acme, "p3", "Github-corp", "github", None).await?;
    provider_row(&acme, "p1", "okta", "oidc", Some("Okta")).await?;
    provider_row(&acme, "p2", "adfs", "saml", None).await?;
    provider_row(&other, "p9", "outsider", "oidc", None).await?;
    provider_config("p1", "clientId", "abc").await?;
    provider_config("p1", "clientSecret", "hunter2").await?;

    let list = |query: &str| {
        let path = format!("{BASE}{query}");
        let app = &app;
        let token = &token;

        async move {
            let response = app.get(path).token(token).await;
            response.assert_status(200);
            response.json()
        }
    };

    let all = list("").await;
    assert_eq!(aliases(&all), ["adfs", "Github-corp", "okta"]);
    assert!(all[2].get("config").is_none(), "the brief list has no config");
    assert_eq!(all[2]["providerId"], "oidc");
    assert_eq!(all[2]["displayName"], "Okta");
    assert!(all[0].get("displayName").is_none());

    let full = list("?briefRepresentation=false").await;
    assert_eq!(
        full[2]["config"],
        json!({"clientId": "abc", "clientSecret": "**********"})
    );
    assert_eq!(full[0]["config"], json!({}));

    assert_eq!(aliases(&list("?search=GIT").await), ["Github-corp"]);
    assert_eq!(aliases(&list("?type=oidc").await), ["okta"]);
    assert_eq!(aliases(&list("?first=1&max=1").await), ["Github-corp"]);
    assert_eq!(aliases(&list("?first=2&max=5").await), ["okta"]);
    assert_eq!(list("?search=nothing").await, json!([]));
    assert_eq!(aliases(&list("?capability=USER_LINKING&realmOnly=true").await).len(), 3);
    assert_eq!(aliases(&list("?first=-1&max=abc").await).len(), 3);

    Ok(())
}

#[laravel::test]
async fn an_admin_gets_an_identity_provider(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    provider_row(&acme, "p1", "okta", "oidc", Some("Okta")).await?;
    provider_row(&acme, "p2", "adfs", "saml", None).await?;
    provider_config("p1", "clientId", "abc").await?;
    provider_config("p1", "clientSecret", "hunter2").await?;
    provider_config("p1", "backupSecretKey", "more").await?;

    let response = app.get(format!("{BASE}/okta")).token(&token).await;
    response.assert_status(200);
    assert_eq!(
        response.json(),
        json!({
            "alias": "okta",
            "displayName": "Okta",
            "internalId": "p1",
            "providerId": "oidc",
            "enabled": true,
            "trustEmail": false,
            "storeToken": false,
            "addReadTokenRoleOnCreate": true,
            "authenticateByDefault": false,
            "linkOnly": false,
            "config": {"backupSecretKey": "**********", "clientId": "abc", "clientSecret": "**********"}
        })
    );

    let plain = app.get(format!("{BASE}/adfs")).token(&token).await.json();
    assert!(plain.get("displayName").is_none());
    assert_eq!(plain["config"], json!({}));

    Ok(())
}

#[laravel::test]
async fn foreign_and_odd_aliases_are_404_and_encoded_on_reads(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    provider_row(&acme, "p1", "okta", "oidc", None).await?;
    provider_row(&other, "p9", "outsider", "oidc", None).await?;
    let long = "x".repeat(4000);

    for alias in ["outsider", "p1", "%00", "a%20b", "a%2Fb", "missing", long.as_str()] {
        let response = app.get(format!("{BASE}/{alias}")).token(&token).await;
        response.assert_status(404);
        assert_eq!(
            response.json()["errorMessage"],
            "Identity provider not found.",
            "{alias}"
        );
    }

    let missing = app
        .get("/admin/realms/missing/identity-provider/instances")
        .token(&token)
        .await;
    missing.assert_status(404);
    assert_eq!(missing.json()["errorMessage"], "Realm not found.");

    Ok(())
}
