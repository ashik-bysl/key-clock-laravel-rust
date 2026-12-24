use app::actions::auth::seed::seed_admin;
use app::models::{IdentityProvider, Realm, UserEntity};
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

async fn user_row(realm: &Realm, id: &str, username: &str) -> laravel::Result<UserEntity> {
    create!(UserEntity {
        id: id,
        username: username,
        realm_id: realm.id.clone(),
        enabled: true,
        email_constraint: uuid::Uuid::new_v4().to_string()
    })
    .await
}

async fn link_row(realm: &Realm, alias: &str, user: &str) -> laravel::Result<()> {
    db::table("federated_identity")
        .insert(
            values! { identity_provider: alias, realm_id: realm.id.as_str(), federated_user_id: "ext", user_id: user },
        )
        .await?;

    Ok(())
}

async fn mapper_row(realm: &Realm, id: &str, alias: &str) -> laravel::Result<()> {
    db::table("identity_provider_mapper")
        .insert(values! { id: id, name: id, idp_alias: alias, idp_mapper_name: "hardcoded-role-idp-mapper", realm_id: realm.id.as_str() })
        .await?;
    db::table("idp_mapper_config")
        .insert(values! { idp_mapper_id: id, name: "role", value: "admin" })
        .await?;

    Ok(())
}

async fn count_where(table: &str, column: &str, value: &str) -> laravel::Result<u64> {
    db::table(table).filter(db::col(column).eq(value)).count().await
}

fn config_of(response: &Value) -> Value {
    response["config"].clone()
}

#[laravel::test]
async fn an_admin_creates_an_identity_provider(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;

    let response = app
        .post(BASE)
        .token(&token)
        .json(json!({
            "alias": "my idp é",
            "displayName": "Mine",
            "providerId": "oidc",
            "enabled": true,
            "trustEmail": true,
            "storeToken": true,
            "addReadTokenRoleOnCreate": false,
            "authenticateByDefault": true,
            "linkOnly": true,
            "config": {"clientId": "abc", "pkce": true, "timeout": 30, "clientSecret": "s3cret"}
        }))
        .await;
    response.assert_status(201);
    assert_eq!(response.text(), "");
    let location = response.header("Location").expect("a location");
    assert!(
        location.ends_with("/admin/realms/acme/identity-provider/instances/my%20idp%20%C3%A9"),
        "{location}"
    );

    let plain = app
        .post(BASE)
        .token(&token)
        .json(json!({"alias": "plain", "providerId": "saml"}))
        .await;
    plain.assert_status(201);

    let stored = app.get(format!("{BASE}/plain")).token(&token).await.json();
    assert_eq!(stored["enabled"], true);
    assert_eq!(stored["trustEmail"], false);
    assert_eq!(stored["addReadTokenRoleOnCreate"], true);
    assert_eq!(stored["config"], json!({}));

    let full = app.get(format!("{BASE}/my%20idp%20%C3%A9")).token(&token).await;
    full.assert_status(200);
    let full = full.json();
    assert_eq!(full["alias"], "my idp é");
    assert_eq!(full["displayName"], "Mine");
    assert_eq!(full["trustEmail"], true);
    assert_eq!(full["storeToken"], true);
    assert_eq!(full["addReadTokenRoleOnCreate"], false);
    assert_eq!(full["authenticateByDefault"], true);
    assert_eq!(full["linkOnly"], true);
    assert_eq!(
        config_of(&full),
        json!({"clientId": "abc", "clientSecret": "**********", "pkce": "true", "timeout": "30"})
    );
    assert_eq!(
        count_where("identity_provider_config", "name", "clientSecret").await?,
        1
    );
    let secret: Vec<String> = db::table("identity_provider_config")
        .filter(db::col("name").eq("clientSecret"))
        .pluck("value")
        .await?;
    assert_eq!(secret, ["s3cret"]);

    Ok(())
}

async fn stored_config(id: &str, name: &str) -> laravel::Result<Vec<String>> {
    db::table("identity_provider_config")
        .filter(db::col("identity_provider_id").eq(id))
        .filter(db::col("name").eq(name))
        .pluck("value")
        .await
}

#[laravel::test]
async fn secrets_are_masked_and_kept(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    provider_row(&acme, "p1", "okta", "oidc", None).await?;
    provider_config("p1", "clientId", "abc").await?;
    provider_config("p1", "clientSecret", "old").await?;
    provider_config("p1", "backupSecretKey", "old2").await?;

    app.put(format!("{BASE}/okta"))
        .token(&token)
        .json(json!({"alias": "okta", "providerId": "oidc", "config": {
            "clientId": "new", "clientSecret": "**********", "backupSecretKey": "fresh"
        }}))
        .await
        .assert_status(204);
    assert_eq!(stored_config("p1", "clientSecret").await?, ["old"]);
    assert_eq!(stored_config("p1", "backupSecretKey").await?, ["fresh"]);
    assert_eq!(stored_config("p1", "clientId").await?, ["new"]);

    app.put(format!("{BASE}/okta"))
        .token(&token)
        .json(json!({"alias": "okta", "providerId": "oidc", "config": {"clientId": "new"}}))
        .await
        .assert_status(204);
    assert!(
        stored_config("p1", "clientSecret").await?.is_empty(),
        "a key left out is removed"
    );

    let shown = app
        .get(format!("{BASE}?briefRepresentation=false"))
        .token(&token)
        .await
        .json();
    assert_eq!(shown[0]["config"], json!({"clientId": "new"}));

    Ok(())
}

#[laravel::test]
async fn updating_an_identity_provider_replaces_its_config(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    provider_row(&acme, "p1", "okta", "oidc", Some("Old")).await?;
    provider_config("p1", "a", "1").await?;
    provider_config("p1", "b", "2").await?;

    app.put(format!("{BASE}/okta"))
        .token(&token)
        .json(json!({
            "alias": "okta", "providerId": "oidc", "displayName": "New", "enabled": false,
            "trustEmail": true, "config": {"b": "3", "c": "4"}
        }))
        .await
        .assert_status(204);

    let shown = app.get(format!("{BASE}/okta")).token(&token).await.json();
    assert_eq!(shown["displayName"], "New");
    assert_eq!(shown["enabled"], false);
    assert_eq!(shown["trustEmail"], true);
    assert_eq!(shown["internalId"], "p1");
    assert_eq!(config_of(&shown), json!({"b": "3", "c": "4"}));

    app.put(format!("{BASE}/okta"))
        .token(&token)
        .json(json!({"alias": "okta", "providerId": "oidc"}))
        .await
        .assert_status(204);
    let shown = app.get(format!("{BASE}/okta")).token(&token).await.json();
    assert!(shown.get("displayName").is_none(), "a name left out is cleared");
    assert_eq!(config_of(&shown), json!({}));

    Ok(())
}

#[laravel::test]
async fn renaming_a_provider_moves_its_mappers_and_links(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    provider_row(&acme, "p1", "okta", "oidc", None).await?;
    provider_row(&acme, "p2", "taken", "oidc", None).await?;
    provider_row(&other, "p9", "okta", "oidc", None).await?;
    user_row(&acme, "u1", "ann").await?;
    user_row(&other, "u9", "bob").await?;
    mapper_row(&acme, "m1", "okta").await?;
    mapper_row(&other, "m9", "okta").await?;
    link_row(&acme, "okta", "u1").await?;
    link_row(&other, "okta", "u9").await?;

    let taken = app
        .put(format!("{BASE}/okta"))
        .token(&token)
        .json(json!({"alias": "taken", "providerId": "oidc"}))
        .await;
    taken.assert_status(409);
    assert_eq!(taken.json()["errorMessage"], "Identity provider already exists.");
    assert_eq!(count_where("identity_provider_mapper", "idp_alias", "okta").await?, 2);
    assert_eq!(count_where("federated_identity", "identity_provider", "okta").await?, 2);

    app.put(format!("{BASE}/okta"))
        .token(&token)
        .json(json!({"alias": "okta2", "providerId": "oidc"}))
        .await
        .assert_status(204);

    assert_eq!(count_where("identity_provider_mapper", "idp_alias", "okta2").await?, 1);
    assert_eq!(
        count_where("federated_identity", "identity_provider", "okta2").await?,
        1
    );
    let left: Vec<String> = db::table("identity_provider_mapper")
        .filter(db::col("idp_alias").eq("okta"))
        .pluck("realm_id")
        .await?;
    assert_eq!(left, ["realm-other"], "the other realm keeps its alias");
    let links: Vec<String> = db::table("federated_identity")
        .filter(db::col("identity_provider").eq("okta"))
        .pluck("user_id")
        .await?;
    assert_eq!(links, ["u9"]);
    app.get(format!("{BASE}/okta")).token(&token).await.assert_status(404);
    app.get(format!("{BASE}/okta2")).token(&token).await.assert_status(200);

    app.put(format!("{BASE}/okta2"))
        .token(&token)
        .json(json!({"alias": "okta2", "providerId": "oidc"}))
        .await
        .assert_status(204);

    Ok(())
}

#[laravel::test]
async fn deleting_a_provider_removes_its_mappers_and_links(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    provider_row(&acme, "p1", "okta", "oidc", None).await?;
    provider_row(&acme, "p2", "adfs", "saml", None).await?;
    provider_row(&other, "p9", "okta", "oidc", None).await?;
    provider_config("p1", "clientId", "abc").await?;
    provider_config("p2", "clientId", "keep").await?;
    user_row(&acme, "u1", "ann").await?;
    user_row(&other, "u9", "bob").await?;
    mapper_row(&acme, "m1", "okta").await?;
    mapper_row(&acme, "m2", "adfs").await?;
    mapper_row(&other, "m9", "okta").await?;
    link_row(&acme, "okta", "u1").await?;
    link_row(&acme, "adfs", "u1").await?;
    link_row(&other, "okta", "u9").await?;

    let gone = app.delete(format!("{BASE}/okta")).token(&token).await;
    gone.assert_status(204);
    assert_eq!(gone.text(), "");
    app.get(format!("{BASE}/okta")).token(&token).await.assert_status(404);
    app.delete(format!("{BASE}/okta"))
        .token(&token)
        .await
        .assert_status(404);

    assert_eq!(
        count_where("identity_provider_config", "identity_provider_id", "p1").await?,
        0
    );
    assert_eq!(count_where("identity_provider_mapper", "id", "m1").await?, 0);
    assert_eq!(count_where("idp_mapper_config", "idp_mapper_id", "m1").await?, 0);
    assert_eq!(
        count_where("federated_identity", "user_id", "u1").await?,
        1,
        "only the adfs link stays"
    );
    assert_eq!(
        count_where("identity_provider_config", "identity_provider_id", "p2").await?,
        1
    );
    assert_eq!(count_where("identity_provider_mapper", "id", "m2").await?, 1);
    assert_eq!(count_where("identity_provider", "internal_id", "p9").await?, 1);
    assert_eq!(count_where("identity_provider_mapper", "id", "m9").await?, 1);
    assert_eq!(count_where("federated_identity", "user_id", "u9").await?, 1);

    app.delete("/admin/realms/other").token(&token).await.assert_status(204);
    assert_eq!(count_where("identity_provider", "internal_id", "p9").await?, 0);
    assert_eq!(count_where("identity_provider_mapper", "id", "m9").await?, 0);
    assert_eq!(count_where("idp_mapper_config", "idp_mapper_id", "m9").await?, 0);

    Ok(())
}

#[laravel::test]
async fn invalid_providers_and_mappers_are_400(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    provider_row(&acme, "p1", "okta", "oidc", None).await?;
    provider_row(&acme, "p2", "adfs", "saml", None).await?;
    let many: serde_json::Map<String, Value> = (0..201).map(|n| (format!("k{n}"), json!("v"))).collect();
    let long = "x".repeat(300);

    let bad = vec![
        json!([]),
        json!("text"),
        json!({}),
        json!({"providerId": "oidc"}),
        json!({"alias": "", "providerId": "oidc"}),
        json!({"alias": 5, "providerId": "oidc"}),
        json!({"alias": "a/b", "providerId": "oidc"}),
        json!({"alias": "a\u{0}b", "providerId": "oidc"}),
        json!({"alias": long, "providerId": "oidc"}),
        json!({"alias": "x"}),
        json!({"alias": "x", "providerId": "nope"}),
        json!({"alias": "x", "providerId": 5}),
        json!({"alias": "x", "providerId": "oidc", "config": []}),
        json!({"alias": "x", "providerId": "oidc", "config": {"a": {"b": 1}}}),
        json!({"alias": "x", "providerId": "oidc", "config": {"a": [1]}}),
        json!({"alias": "x", "providerId": "oidc", "config": {"": "v"}}),
        json!({"alias": "x", "providerId": "oidc", "config": {long.clone(): "v"}}),
        json!({"alias": "x", "providerId": "oidc", "config": many}),
        json!({"alias": "x", "providerId": "oidc", "enabled": "yes"}),
        json!({"alias": "x", "providerId": "oidc", "displayName": 5}),
    ];

    for body in &bad {
        let response = app.post(BASE).token(&token).json(body.clone()).await;
        assert_eq!(response.status(), 400, "{body}");
        assert_eq!(count_where("identity_provider", "realm_id", "realm-acme").await?, 2);
    }

    let not_json = app
        .post(BASE)
        .token(&token)
        .body("{")
        .header("content-type", "application/json")
        .await;
    not_json.assert_status(400);
    let multipart = app
        .post(BASE)
        .token(&token)
        .body("x")
        .header("content-type", "multipart/form-data; boundary=x")
        .await;
    multipart.assert_status(400);

    let duplicate = app
        .post(BASE)
        .token(&token)
        .json(json!({"alias": "okta", "providerId": "saml"}))
        .await;
    duplicate.assert_status(409);
    assert_eq!(duplicate.json()["errorMessage"], "Identity provider already exists.");

    for body in &bad {
        let response = app.put(format!("{BASE}/okta")).token(&token).json(body.clone()).await;
        assert_eq!(response.status(), 400, "{body}");
    }
    let changed = app
        .put(format!("{BASE}/okta"))
        .token(&token)
        .json(json!({"alias": "okta", "providerId": "saml"}))
        .await;
    changed.assert_status(400);
    assert_eq!(changed.json()["errorMessage"], "The provider type cannot be changed.");
    let unknown = app
        .post(BASE)
        .token(&token)
        .json(json!({"alias": "y", "providerId": "nope"}))
        .await;
    assert_eq!(unknown.json()["errorMessage"], "Unknown identity provider type.");

    let kept = app.get(format!("{BASE}/okta")).token(&token).await.json();
    assert_eq!(kept["providerId"], "oidc");
    assert_eq!(kept["config"], json!({}));

    Ok(())
}

#[laravel::test]
async fn foreign_and_odd_aliases_are_404_and_encoded_on_writes(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    provider_row(&acme, "p1", "okta", "oidc", None).await?;
    provider_row(&other, "p9", "outsider", "oidc", None).await?;
    let long = "x".repeat(4000);
    let body = json!({"alias": "x", "providerId": "oidc"});

    for alias in ["outsider", "p1", "%00", "a%20b", "a%2Fb", "missing", long.as_str()] {
        let put = app
            .put(format!("{BASE}/{alias}"))
            .token(&token)
            .json(body.clone())
            .await;
        put.assert_status(404);
        assert_eq!(put.json()["errorMessage"], "Identity provider not found.", "{alias}");
        app.delete(format!("{BASE}/{alias}"))
            .token(&token)
            .await
            .assert_status(404);
    }

    for response in [
        app.post("/admin/realms/missing/identity-provider/instances")
            .token(&token)
            .json(body.clone())
            .await,
        app.put("/admin/realms/missing/identity-provider/instances/okta")
            .token(&token)
            .json(body.clone())
            .await,
        app.delete("/admin/realms/missing/identity-provider/instances/okta")
            .token(&token)
            .await,
    ] {
        response.assert_status(404);
        assert_eq!(response.json()["errorMessage"], "Realm not found.");
    }

    assert_eq!(count_where("identity_provider", "realm_id", "realm-acme").await?, 1);
    assert_eq!(count_where("identity_provider", "realm_id", "realm-other").await?, 1);
    assert_eq!(app.post(BASE).json(body.clone()).await.status(), 401);
    assert_eq!(app.put(format!("{BASE}/okta")).json(body).await.status(), 401);
    assert_eq!(app.delete(format!("{BASE}/okta")).await.status(), 401);

    Ok(())
}
