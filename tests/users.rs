use app::actions::auth::keys::create_signing_key;
use app::actions::auth::password::set_password;
use app::actions::auth::seed::seed_admin;
use app::models::{
    Client, ClientSession, KeycloakGroup, KeycloakRole, Realm, UserAttribute, UserEntity, UserRoleMapping, UserSession,
};
use laravel::db::{self, values};
use laravel::model::create;
use laravel::testing::prelude::*;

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

async fn attribute(user_id: &str, name: &str, value: &str) -> laravel::Result<()> {
    create!(UserAttribute {
        id: uuid::Uuid::new_v4().to_string(),
        name: name,
        value: value,
        user_id: user_id
    })
    .await?;

    Ok(())
}

#[laravel::test]
async fn reading_a_user_requires_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.get("/admin/realms/master/users/x").await.assert_status(401);

    Ok(())
}

#[laravel::test]
async fn an_admin_gets_a_user(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    create!(UserEntity {
        id: "u1",
        username: "jo",
        email: "jo@example.com",
        first_name: "Jo",
        realm_id: acme.id.clone(),
        enabled: true,
        created_timestamp: 1_700_000_000_000_i64,
        email_constraint: "c1"
    })
    .await?;
    attribute("u1", "a", "1").await?;
    attribute("u1", "a", "2").await?;
    attribute("u1", "b", "x").await?;

    let response = app.get("/admin/realms/acme/users/u1").token(&token).await;
    response.assert_status(200);

    let body = response.json();
    assert_eq!(body["id"], "u1");
    assert_eq!(body["username"], "jo");
    assert_eq!(body["email"], "jo@example.com");
    assert_eq!(body["firstName"], "Jo");
    assert_eq!(body["enabled"], true);
    assert_eq!(body["emailVerified"], false);
    assert_eq!(body["createdTimestamp"], 1_700_000_000_000_i64);
    assert_eq!(body["attributes"]["b"], json!(["x"]));
    assert_eq!(body["attributes"]["a"].as_array().expect("two values").len(), 2);
    for hidden in ["credentials", "password", "secretData"] {
        assert!(body.get(hidden).is_none(), "{hidden} must not be returned");
    }

    Ok(())
}

#[laravel::test]
async fn an_unknown_user_or_realm_is_a_404(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;

    let response = app.get("/admin/realms/acme/users/nope").token(&token).await;
    response.assert_status(404);
    assert!(response.json()["errorMessage"].is_string());

    app.get("/admin/realms/nope/users/u1")
        .token(&token)
        .await
        .assert_status(404);

    Ok(())
}

#[laravel::test]
async fn a_user_of_another_realm_is_not_reachable(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;
    let other = realm_row("other").await?;
    user_row(&other, "u1", "jo").await?;

    app.get("/admin/realms/acme/users/u1")
        .token(&token)
        .await
        .assert_status(404);
    app.get("/admin/realms/acme/users/u1/unmanagedAttributes")
        .token(&token)
        .await
        .assert_status(404);
    app.get("/admin/realms/other/users/u1")
        .token(&token)
        .await
        .assert_status(200);

    Ok(())
}

#[laravel::test]
async fn unmanaged_attributes_lists_every_attribute(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    user_row(&acme, "u1", "jo").await?;
    attribute("u1", "b", "x").await?;

    app.get("/admin/realms/acme/users/u1/unmanagedAttributes")
        .await
        .assert_status(401);
    app.get("/admin/realms/acme/users/u1/unmanagedAttributes")
        .token(&token)
        .await
        .assert_status(200)
        .assert_json(json!({ "b": ["x"] }));
    app.get("/admin/realms/acme/users/nope/unmanagedAttributes")
        .token(&token)
        .await
        .assert_status(404);

    Ok(())
}

async fn usernames(app: &Application, token: &str, path: &str) -> Vec<String> {
    let response = app.get(path).token(token).await;
    response.assert_status(200);

    response
        .json()
        .as_array()
        .expect("an array")
        .iter()
        .map(|user| user["username"].as_str().expect("a username").to_string())
        .collect()
}

async fn person(realm: &Realm, username: &str, email: &str, first: &str, last: &str) -> laravel::Result<UserEntity> {
    create!(UserEntity {
        id: format!("id-{username}"),
        username: username,
        email: email,
        first_name: first,
        last_name: last,
        realm_id: realm.id.clone(),
        enabled: true,
        email_constraint: uuid::Uuid::new_v4().to_string()
    })
    .await
}

#[laravel::test]
async fn listing_and_counting_users_require_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.get("/admin/realms/master/users").await.assert_status(401);
    app.get("/admin/realms/master/users/count").await.assert_status(401);

    Ok(())
}

#[laravel::test]
async fn an_admin_lists_the_users_of_a_realm(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    user_row(&acme, "u2", "zed").await?;
    user_row(&acme, "u1", "amy").await?;
    user_row(&other, "u3", "intruder").await?;
    attribute("u1", "k", "v").await?;

    let response = app.get("/admin/realms/acme/users").token(&token).await;
    response.assert_status(200);

    let users = response.json();
    assert_eq!(users[0]["username"], "amy");
    assert_eq!(users[1]["username"], "zed");
    assert_eq!(users.as_array().expect("an array").len(), 2);
    assert_eq!(users[0]["attributes"]["k"], json!(["v"]));

    app.get("/admin/realms/nope/users")
        .token(&token)
        .await
        .assert_status(404);

    Ok(())
}

#[laravel::test]
async fn brief_representation_has_only_the_short_fields(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    person(&acme, "jo", "jo@example.com", "Jo", "Doe").await?;
    attribute("id-jo", "k", "v").await?;

    let response = app
        .get("/admin/realms/acme/users?briefRepresentation=true")
        .token(&token)
        .await;
    response.assert_status(200);

    let user = &response.json()[0];
    assert_eq!(user["username"], "jo");
    assert_eq!(user["lastName"], "Doe");
    assert!(user.get("attributes").is_none());
    assert!(user.get("createdTimestamp").is_none());

    Ok(())
}

#[laravel::test]
async fn paging_values_are_bounded(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    for name in ["a", "b", "c", "d", "e"] {
        user_row(&acme, &format!("id-{name}"), name).await?;
    }

    assert_eq!(
        usernames(&app, &token, "/admin/realms/acme/users?first=1&max=2").await,
        ["b", "c"]
    );
    assert_eq!(
        usernames(&app, &token, "/admin/realms/acme/users?first=4&max=10").await,
        ["e"]
    );
    for query in ["first=-1", "max=abc", "max=0", "max=-5", "max=999999", "first=999999"] {
        let found = usernames(&app, &token, &format!("/admin/realms/acme/users?{query}")).await;
        assert!(found.len() <= 5, "{query}");
    }

    Ok(())
}

#[laravel::test]
async fn filters_match_as_documented(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    person(&acme, "jo", "jo@example.com", "Joanna", "Smith").await?;
    person(&acme, "joe", "joe@example.org", "Joe", "Jones").await?;
    person(&acme, "amy", "amy@example.com", "Amy", "Joyce").await?;
    let list = |query: &str| format!("/admin/realms/acme/users?{query}");

    assert_eq!(usernames(&app, &token, &list("username=jo")).await, ["jo", "joe"]);
    assert_eq!(usernames(&app, &token, &list("username=jo&exact=true")).await, ["jo"]);
    assert_eq!(usernames(&app, &token, &list("email=EXAMPLE.ORG")).await, ["joe"]);
    assert_eq!(
        usernames(&app, &token, &list("firstName=joe&exact=true")).await,
        ["joe"]
    );
    assert_eq!(usernames(&app, &token, &list("lastName=joy")).await, ["amy"]);
    assert_eq!(usernames(&app, &token, &list("search=jo")).await, ["amy", "jo", "joe"]);
    assert_eq!(usernames(&app, &token, &list("search=*oy*")).await, ["amy"]);
    assert_eq!(usernames(&app, &token, &list("search=%22joe%22")).await, ["joe"]);
    assert_eq!(usernames(&app, &token, &list("search=smith")).await, ["jo"]);

    Ok(())
}

#[laravel::test]
async fn flag_date_attribute_and_idp_filters(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let make = |id: &'static str, username: &'static str, enabled: bool, verified: bool, created: i64| {
        let realm_id = acme.id.clone();
        async move {
            create!(UserEntity {
                id: id,
                username: username,
                realm_id: realm_id,
                enabled: enabled,
                email_verified: verified,
                created_timestamp: created,
                email_constraint: uuid::Uuid::new_v4().to_string()
            })
            .await
        }
    };
    make("1", "old", true, true, 1_600_000_000_000).await?;
    make("2", "mid", false, false, 1_700_000_000_000).await?;
    make("3", "new", true, false, 1_800_000_000_000).await?;
    attribute("1", "team", "red").await?;
    attribute("1", "tier", "gold").await?;
    attribute("2", "team", "red").await?;
    laravel::db::table("federated_identity")
        .insert(laravel::db::values! { identity_provider: "github", realm_id: acme.id.clone(), federated_user_id: "gh-1", federated_username: "old", user_id: "1" })
        .await?;
    let list = |query: &str| format!("/admin/realms/acme/users?{query}");

    assert_eq!(usernames(&app, &token, &list("enabled=false")).await, ["mid"]);
    assert_eq!(usernames(&app, &token, &list("emailVerified=true")).await, ["old"]);
    assert_eq!(
        usernames(&app, &token, &list("createdAfter=1700000000000")).await,
        ["mid", "new"]
    );
    assert_eq!(
        usernames(&app, &token, &list("createdBefore=1700000000000")).await,
        ["mid", "old"]
    );
    assert_eq!(
        usernames(&app, &token, &list("createdAfter=2020-09-13&createdBefore=2023-11-14")).await,
        ["mid", "old"]
    );
    assert_eq!(usernames(&app, &token, &list("q=team:red")).await, ["mid", "old"]);
    assert_eq!(usernames(&app, &token, &list("q=team:red%20tier:gold")).await, ["old"]);
    assert_eq!(usernames(&app, &token, &list("idpAlias=github")).await, ["old"]);
    assert_eq!(
        usernames(&app, &token, &list("idpAlias=github&idpUserId=gh-2")).await,
        Vec::<String>::new()
    );

    Ok(())
}

#[laravel::test]
async fn an_unparsable_date_or_q_pair_is_a_400(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;

    for query in [
        "createdAfter=yesterday",
        "createdBefore=2020-13-45",
        "q=novalue",
        "q=:x",
    ] {
        let response = app.get(format!("/admin/realms/acme/users?{query}")).token(&token).await;
        response.assert_status(400);
        assert!(response.json()["errorMessage"].is_string(), "{query}");
    }

    Ok(())
}

#[laravel::test]
async fn filters_treat_wildcards_as_text(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    for name in ["a_b", "axb", "100%"] {
        user_row(&acme, &format!("id-{name}"), name).await?;
    }
    let list = |query: &str| format!("/admin/realms/acme/users?{query}");

    assert_eq!(usernames(&app, &token, &list("username=a_b")).await, ["a_b"]);
    assert_eq!(usernames(&app, &token, &list("username=%25")).await, ["100%"]);
    assert_eq!(usernames(&app, &token, &list("search=a_b")).await, ["a_b"]);
    assert!(
        usernames(&app, &token, &list("username=%27%20OR%201%3D1%20--"))
            .await
            .is_empty()
    );

    Ok(())
}

#[laravel::test]
async fn usernames_are_case_insensitive(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    user_row(&acme, "u1", "jo").await?;

    assert_eq!(
        usernames(&app, &token, "/admin/realms/acme/users?username=JO&exact=true").await,
        ["jo"]
    );

    Ok(())
}

#[laravel::test]
async fn count_matches_the_list(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    person(&acme, "jo", "jo@example.com", "Jo", "A").await?;
    person(&acme, "amy", "amy@example.com", "Amy", "B").await?;
    person(&other, "joe", "joe@example.com", "Joe", "C").await?;

    app.get("/admin/realms/acme/users/count")
        .token(&token)
        .await
        .assert_status(200)
        .assert_json(json!(2));
    app.get("/admin/realms/acme/users/count?search=jo")
        .token(&token)
        .await
        .assert_json(json!(1));
    app.get("/admin/realms/acme/users/count?createdAfter=nope")
        .token(&token)
        .await
        .assert_status(400);
    app.get("/admin/realms/nope/users/count")
        .token(&token)
        .await
        .assert_status(404);

    Ok(())
}

fn users_path(realm: &str) -> String {
    format!("/admin/realms/{realm}/users")
}

fn now_millis() -> i64 {
    jsonwebtoken::get_current_timestamp() as i64 * 1000
}

#[laravel::test]
async fn creating_a_user_requires_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.post("/admin/realms/master/users")
        .json(json!({ "username": "jo" }))
        .await
        .assert_status(401);

    Ok(())
}

#[laravel::test]
async fn an_admin_creates_a_user(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;

    let response = app
        .post(users_path("acme"))
        .token(&token)
        .json(json!({
            "username": "Jo", "email": "Jo@Example.com", "firstName": "Jo", "lastName": "Doe",
            "emailVerified": true, "attributes": { "k": ["v", "w"], "n": 5 }
        }))
        .await;
    response.assert_status(201);

    let location = response.header("Location").expect("a Location header").to_string();
    let prefix = format!("{}/admin/realms/acme/users/", laravel::config().app.url);
    assert!(location.starts_with(&prefix), "{location}");

    let id = location.trim_start_matches(&prefix);
    let body = app
        .get(format!("/admin/realms/acme/users/{id}"))
        .token(&token)
        .await
        .json();
    assert_eq!(body["username"], "jo");
    assert_eq!(body["email"], "jo@example.com");
    assert_eq!(body["firstName"], "Jo");
    assert_eq!(body["emailVerified"], true);
    assert_eq!(body["enabled"], false);
    assert_eq!(body["attributes"]["n"], json!(["5"]));
    assert_eq!(body["attributes"]["k"].as_array().expect("two values").len(), 2);
    assert!((now_millis() - body["createdTimestamp"].as_i64().expect("a timestamp")).abs() < 60_000);

    Ok(())
}

#[laravel::test]
async fn a_created_user_with_a_password_can_log_in(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    create_signing_key(&acme.id).await?;
    create!(Client {
        id: "web-id",
        client_id: "web",
        realm_id: acme.id.clone(),
        enabled: true,
        public_client: true,
        direct_access_grants_enabled: true,
        protocol: "openid-connect",
    })
    .await?;

    app.post(users_path("acme"))
        .token(&token)
        .json(json!({
            "username": "jo", "enabled": true,
            "credentials": [{ "type": "password", "value": "secret", "temporary": false }]
        }))
        .await
        .assert_status(201);

    app.post("/realms/acme/protocol/openid-connect/token")
        .form([
            ("grant_type", "password"),
            ("client_id", "web"),
            ("username", "jo"),
            ("password", "secret"),
        ])
        .await
        .assert_status(200);
    let listed = app.get(users_path("acme")).token(&token).await.json().to_string();
    assert!(!listed.contains("secret"));

    Ok(())
}

#[laravel::test]
async fn a_temporary_password_adds_a_required_action(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;

    app.post(users_path("acme"))
        .token(&token)
        .json(
            json!({ "username": "jo", "credentials": [{ "type": "password", "value": "secret", "temporary": true }] }),
        )
        .await
        .assert_status(201);

    let actions = laravel::db::table("user_required_action")
        .pluck::<String>("required_action")
        .await?;
    assert_eq!(actions, ["UPDATE_PASSWORD"]);

    Ok(())
}

#[laravel::test]
async fn usernames_are_case_insensitive_on_create(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;

    app.post(users_path("acme"))
        .token(&token)
        .json(json!({ "username": "Jo" }))
        .await
        .assert_status(201);

    let response = app
        .post(users_path("acme"))
        .token(&token)
        .json(json!({ "username": "jo" }))
        .await;
    response.assert_status(409);
    assert!(response.json()["errorMessage"].is_string());
    assert_eq!(
        UserEntity::query()
            .filter(UserEntity::username.eq("jo"))
            .count()
            .await?,
        1
    );

    Ok(())
}

#[laravel::test]
async fn the_same_username_in_another_realm_is_allowed(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;
    realm_row("other").await?;

    app.post(users_path("acme"))
        .token(&token)
        .json(json!({ "username": "jo" }))
        .await
        .assert_status(201);
    app.post(users_path("other"))
        .token(&token)
        .json(json!({ "username": "jo" }))
        .await
        .assert_status(201);

    Ok(())
}

#[laravel::test]
async fn users_without_an_email_never_conflict(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;

    app.post(users_path("acme"))
        .token(&token)
        .json(json!({ "username": "a" }))
        .await
        .assert_status(201);
    app.post(users_path("acme"))
        .token(&token)
        .json(json!({ "username": "b" }))
        .await
        .assert_status(201);

    Ok(())
}

#[laravel::test]
async fn a_used_email_is_a_conflict_unless_duplicates_are_allowed(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;

    app.post(users_path("acme"))
        .token(&token)
        .json(json!({ "username": "a", "email": "x@example.com" }))
        .await
        .assert_status(201);
    app.post(users_path("acme"))
        .token(&token)
        .json(json!({ "username": "b", "email": "X@example.com" }))
        .await
        .assert_status(409);

    laravel::db::table("realm")
        .filter(laravel::db::col("id").eq(acme.id.as_str()))
        .update(laravel::db::values! { duplicate_emails_allowed: true })
        .await?;

    app.post(users_path("acme"))
        .token(&token)
        .json(json!({ "username": "b", "email": "x@example.com" }))
        .await
        .assert_status(201);

    Ok(())
}

#[laravel::test]
async fn invalid_bodies_are_rejected(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;
    let long = "a".repeat(256);

    for body in [
        json!([]),
        json!({}),
        json!({ "username": "" }),
        json!({ "username": "   " }),
        json!({ "username": 5 }),
        json!({ "username": long }),
        json!({ "username": "a\u{0}b" }),
        json!({ "username": "a", "enabled": "yes" }),
        json!({ "username": "a", "email": "a@" }),
        json!({ "username": "a", "email": "a@b@c" }),
        json!({ "username": "a", "firstName": long }),
        json!({ "username": "a", "attributes": [] }),
        json!({ "username": "a", "attributes": { "k": { "x": 1 } } }),
        json!({ "username": "a", "credentials": [{ "type": "password" }] }),
        json!({ "username": "a", "credentials": "x" }),
    ] {
        let response = app.post(users_path("acme")).token(&token).json(body.clone()).await;
        response.assert_status(400);
        assert!(response.json()["errorMessage"].is_string(), "no message for {body}");
    }

    app.post(users_path("acme"))
        .token(&token)
        .body("not json")
        .await
        .assert_status(400);
    assert_eq!(UserEntity::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn creating_a_user_in_an_unknown_realm_is_a_404(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;

    app.post(users_path("nope"))
        .token(&token)
        .json(json!({ "username": "jo" }))
        .await
        .assert_status(404);

    Ok(())
}

fn user_path(realm: &str, id: &str) -> String {
    format!("/admin/realms/{realm}/users/{id}")
}

#[laravel::test]
async fn updating_a_user_requires_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.put("/admin/realms/master/users/x")
        .json(json!({}))
        .await
        .assert_status(401);

    Ok(())
}

#[laravel::test]
async fn an_admin_updates_a_user(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    person(&acme, "jo", "jo@example.com", "Jo", "Doe").await?;

    app.put(user_path("acme", "id-jo"))
        .token(&token)
        .json(json!({
            "firstName": "Joanna", "email": "Joanna@Example.com", "enabled": false, "emailVerified": true,
            "createdTimestamp": 5, "id": "other-id"
        }))
        .await
        .assert_status(204);

    let body = app.get(user_path("acme", "id-jo")).token(&token).await.json();
    assert_eq!(body["id"], "id-jo");
    assert_eq!(body["firstName"], "Joanna");
    assert_eq!(body["email"], "joanna@example.com");
    assert_eq!(body["lastName"], "Doe");
    assert_eq!(body["enabled"], false);
    assert_eq!(body["emailVerified"], true);
    assert_ne!(body["createdTimestamp"], 5);

    Ok(())
}

#[laravel::test]
async fn attributes_present_replace_the_whole_map(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    user_row(&acme, "u1", "jo").await?;
    attribute("u1", "a", "1").await?;

    app.put(user_path("acme", "u1"))
        .token(&token)
        .json(json!({ "firstName": "Jo" }))
        .await
        .assert_status(204);
    let body = app.get(user_path("acme", "u1")).token(&token).await.json();
    assert_eq!(body["attributes"]["a"], json!(["1"]));

    app.put(user_path("acme", "u1"))
        .token(&token)
        .json(json!({ "attributes": { "b": ["y", "z"] } }))
        .await
        .assert_status(204);
    let body = app.get(user_path("acme", "u1")).token(&token).await.json();
    assert!(body["attributes"].get("a").is_none());
    assert_eq!(body["attributes"]["b"].as_array().expect("two values").len(), 2);

    Ok(())
}

#[laravel::test]
async fn a_rename_changes_the_username_and_keeps_the_id(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    user_row(&acme, "u1", "jo").await?;

    app.put(user_path("acme", "u1"))
        .token(&token)
        .json(json!({ "username": "Joey" }))
        .await
        .assert_status(204);

    let body = app.get(user_path("acme", "u1")).token(&token).await.json();
    assert_eq!(body["username"], "joey");

    Ok(())
}

#[laravel::test]
async fn a_rename_to_a_used_name_or_email_is_a_conflict(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    person(&acme, "jo", "jo@example.com", "Jo", "A").await?;
    person(&acme, "amy", "amy@example.com", "Amy", "B").await?;

    app.put(user_path("acme", "id-amy"))
        .token(&token)
        .json(json!({ "username": "JO" }))
        .await
        .assert_status(409);
    app.put(user_path("acme", "id-amy"))
        .token(&token)
        .json(json!({ "email": "jo@example.com" }))
        .await
        .assert_status(409);

    let body = app.get(user_path("acme", "id-amy")).token(&token).await.json();
    assert_eq!(body["username"], "amy");
    assert_eq!(body["email"], "amy@example.com");

    Ok(())
}

#[laravel::test]
async fn a_user_keeping_its_own_name_and_email_is_not_a_conflict(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    person(&acme, "jo", "jo@example.com", "Jo", "A").await?;

    app.put(user_path("acme", "id-jo"))
        .token(&token)
        .json(json!({ "username": "jo", "email": "jo@example.com", "firstName": "J" }))
        .await
        .assert_status(204);

    Ok(())
}

#[laravel::test]
async fn invalid_update_bodies_are_rejected(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    person(&acme, "jo", "jo@example.com", "Jo", "A").await?;
    let long = "a".repeat(256);

    for body in [
        json!([]),
        json!({ "username": long }),
        json!({ "enabled": "yes" }),
        json!({ "email": "nope" }),
        json!({ "lastName": "a\u{0}b" }),
        json!({ "attributes": { "k": { "x": 1 } } }),
    ] {
        let response = app
            .put(user_path("acme", "id-jo"))
            .token(&token)
            .json(body.clone())
            .await;
        response.assert_status(400);
        assert!(response.json()["errorMessage"].is_string(), "no message for {body}");
    }
    app.put(user_path("acme", "id-jo"))
        .token(&token)
        .body("not json")
        .await
        .assert_status(400);

    let body = app.get(user_path("acme", "id-jo")).token(&token).await.json();
    assert_eq!(body["username"], "jo");
    assert_eq!(body["enabled"], true);

    Ok(())
}

#[laravel::test]
async fn updating_a_user_of_another_realm_or_an_unknown_user_is_a_404(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;
    let other = realm_row("other").await?;
    user_row(&other, "u1", "jo").await?;

    app.put(user_path("acme", "u1"))
        .token(&token)
        .json(json!({ "firstName": "Hacked" }))
        .await
        .assert_status(404);
    app.put(user_path("acme", "nope"))
        .token(&token)
        .json(json!({}))
        .await
        .assert_status(404);
    app.put(user_path("nope", "u1"))
        .token(&token)
        .json(json!({}))
        .await
        .assert_status(404);

    let body = app.get(user_path("other", "u1")).token(&token).await.json();
    assert!(body.get("firstName").is_none());

    Ok(())
}

async fn snapshot() -> laravel::Result<Vec<(String, u64)>> {
    let tables = db::query!("SELECT tablename FROM pg_tables WHERE schemaname = 'public' ORDER BY 1")
        .select_as::<String>()
        .await?;
    let mut counts = Vec::new();

    for table in tables {
        counts.push((table.clone(), db::table(table.as_str()).count().await?));
    }

    Ok(counts)
}

async fn shared_rows(realm: &Realm) -> laravel::Result<()> {
    create!(Client {
        id: "client",
        client_id: "web",
        realm_id: realm.id.clone(),
        enabled: true,
        protocol: "openid-connect",
    })
    .await?;
    create!(KeycloakRole {
        id: "role",
        name: "member",
        realm_id: realm.id.clone(),
        realm: realm.id.clone()
    })
    .await?;
    create!(KeycloakGroup {
        id: "group",
        name: "staff",
        parent_group: " ",
        realm_id: realm.id.clone()
    })
    .await?;

    Ok(())
}

async fn filled_user(realm: &Realm, name: &str) -> laravel::Result<UserEntity> {
    let id = |kind: &str| format!("{kind}-{name}");
    let user = user_row(realm, &id("user"), name).await?;

    set_password(&user.id, "secret").await?;
    attribute(&user.id, "k", "v").await?;
    create!(UserRoleMapping {
        role_id: "role",
        user_id: user.id.clone()
    })
    .await?;
    db::table("user_group_membership")
        .insert(values! { group_id: "group", user_id: user.id.clone() })
        .await?;
    db::table("user_consent")
        .insert(values! { id: id("consent"), client_id: "client", user_id: user.id.clone() })
        .await?;
    db::table("user_required_action")
        .insert(values! { user_id: user.id.clone(), required_action: "UPDATE_PASSWORD" })
        .await?;
    db::table("federated_identity")
        .insert(values! { identity_provider: "github", realm_id: realm.id.clone(), federated_user_id: id("gh"), user_id: user.id.clone() })
        .await?;
    create!(UserSession {
        id: id("session"),
        realm_id: realm.id.clone(),
        user_id: user.id.clone()
    })
    .await?;
    create!(ClientSession {
        id: id("client-session"),
        client_id: "client",
        session_id: id("session"),
        realm_id: realm.id.clone()
    })
    .await?;
    db::table("offline_user_session")
        .insert(values! {
            user_session_id: id("offline"), user_id: user.id.clone(), realm_id: realm.id.clone(),
            created_on: 1, offline_flag: "1", last_session_refresh: 1
        })
        .await?;
    db::table("offline_client_session")
        .insert(values! {
            user_session_id: id("offline"), client_id: "client", offline_flag: "1",
            client_storage_provider: "local", external_client_id: "local"
        })
        .await?;

    Ok(user)
}

#[laravel::test]
async fn deleting_a_user_requires_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.delete("/admin/realms/master/users/x").await.assert_status(401);

    Ok(())
}

#[laravel::test]
async fn deleting_a_user_removes_everything_that_belongs_to_it(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    shared_rows(&acme).await?;
    filled_user(&acme, "keeper").await?;
    let before = snapshot().await?;
    filled_user(&acme, "goner").await?;
    assert_ne!(snapshot().await?, before);

    app.delete(user_path("acme", "user-goner"))
        .token(&token)
        .await
        .assert_status(204);

    assert_eq!(snapshot().await?, before);
    app.get(user_path("acme", "user-goner"))
        .token(&token)
        .await
        .assert_status(404);
    app.get(user_path("acme", "user-keeper"))
        .token(&token)
        .await
        .assert_status(200);

    Ok(())
}

#[laravel::test]
async fn deleting_a_user_of_another_realm_or_an_unknown_user_is_a_404(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;
    let other = realm_row("other").await?;
    user_row(&other, "u1", "jo").await?;

    app.delete(user_path("acme", "u1"))
        .token(&token)
        .await
        .assert_status(404);
    app.delete(user_path("acme", "nope"))
        .token(&token)
        .await
        .assert_status(404);
    app.delete(user_path("nope", "u1"))
        .token(&token)
        .await
        .assert_status(404);

    app.get(user_path("other", "u1")).token(&token).await.assert_status(200);

    Ok(())
}

fn password_path(realm: &str, id: &str) -> String {
    format!("/admin/realms/{realm}/users/{id}/reset-password")
}

async fn password_login(app: &Application, username: &str, password: &str, expected: u16) {
    app.post("/realms/acme/protocol/openid-connect/token")
        .form([
            ("grant_type", "password"),
            ("client_id", "web"),
            ("username", username),
            ("password", password),
        ])
        .await
        .assert_status(expected);
}

async fn acme_with_login(token: &str, app: &Application) -> laravel::Result<Realm> {
    let _ = (token, app);
    let acme = realm_row("acme").await?;
    create_signing_key(&acme.id).await?;
    create!(Client {
        id: "web-id",
        client_id: "web",
        realm_id: acme.id.clone(),
        enabled: true,
        public_client: true,
        direct_access_grants_enabled: true,
        protocol: "openid-connect",
    })
    .await?;
    let user = create!(UserEntity {
        id: "u1",
        username: "jo",
        realm_id: acme.id.clone(),
        enabled: true,
        email_constraint: uuid::Uuid::new_v4().to_string()
    })
    .await?;
    set_password(&user.id, "old-secret").await?;

    Ok(acme)
}

async fn set_policy(realm: &Realm, policy: &str) -> laravel::Result<()> {
    db::table("realm")
        .filter(db::col("id").eq(realm.id.as_str()))
        .update(values! { password_policy: policy })
        .await?;

    Ok(())
}

#[laravel::test]
async fn resetting_a_password_requires_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.put("/admin/realms/master/users/x/reset-password")
        .json(json!({ "type": "password", "value": "x" }))
        .await
        .assert_status(401);

    Ok(())
}

#[laravel::test]
async fn an_admin_resets_a_password(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    acme_with_login(&token, &app).await?;

    let response = app
        .put(password_path("acme", "u1"))
        .token(&token)
        .json(json!({ "type": "password", "value": "new-secret", "temporary": false }))
        .await;
    response.assert_status(204);
    assert!(response.text().is_empty());

    password_login(&app, "jo", "new-secret", 200).await;
    password_login(&app, "jo", "old-secret", 401).await;

    Ok(())
}

#[laravel::test]
async fn a_temporary_reset_adds_the_required_action_and_a_permanent_one_removes_it(
    app: Application,
) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    acme_with_login(&token, &app).await?;
    let actions = || laravel::db::table("user_required_action").pluck::<String>("required_action");

    app.put(password_path("acme", "u1"))
        .token(&token)
        .json(json!({ "type": "password", "value": "temp-secret", "temporary": true }))
        .await
        .assert_status(204);
    assert_eq!(actions().await?, ["UPDATE_PASSWORD"]);

    app.put(password_path("acme", "u1"))
        .token(&token)
        .json(json!({ "type": "password", "value": "final-secret" }))
        .await
        .assert_status(204);
    assert!(actions().await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn a_failed_reset_keeps_the_old_password(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = acme_with_login(&token, &app).await?;
    set_policy(&acme, "length(8) and digits(1)").await?;

    let response = app
        .put(password_path("acme", "u1"))
        .token(&token)
        .json(json!({ "type": "password", "value": "short" }))
        .await;
    response.assert_status(400);
    assert!(
        response.json()["errorMessage"]
            .as_str()
            .expect("a message")
            .contains("length")
    );

    password_login(&app, "jo", "old-secret", 200).await;
    password_login(&app, "jo", "short", 401).await;

    app.put(password_path("acme", "u1"))
        .token(&token)
        .json(json!({ "type": "password", "value": "long-enough-1" }))
        .await
        .assert_status(204);

    Ok(())
}

#[laravel::test]
async fn invalid_reset_bodies_are_rejected(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    acme_with_login(&token, &app).await?;

    for body in [
        json!([]),
        json!({}),
        json!({ "type": "otp", "value": "x" }),
        json!({ "type": "password" }),
        json!({ "type": "password", "value": "" }),
        json!({ "type": "password", "value": 5 }),
        json!({ "type": "password", "value": "a".repeat(1001) }),
        json!({ "type": "password", "value": "a\u{0}b" }),
        json!({ "type": "password", "value": "x", "temporary": "yes" }),
    ] {
        let response = app
            .put(password_path("acme", "u1"))
            .token(&token)
            .json(body.clone())
            .await;
        response.assert_status(400);
        assert!(response.json()["errorMessage"].is_string(), "no message for {body}");
    }
    app.put(password_path("acme", "u1"))
        .token(&token)
        .body("not json")
        .await
        .assert_status(400);

    password_login(&app, "jo", "old-secret", 200).await;

    Ok(())
}

#[laravel::test]
async fn resetting_the_password_of_another_realm_or_an_unknown_user_is_a_404(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    acme_with_login(&token, &app).await?;
    let other = realm_row("other").await?;
    user_row(&other, "u2", "kim").await?;
    let body = json!({ "type": "password", "value": "new-secret" });

    app.put(password_path("acme", "u2"))
        .token(&token)
        .json(body.clone())
        .await
        .assert_status(404);
    app.put(password_path("acme", "nope"))
        .token(&token)
        .json(body.clone())
        .await
        .assert_status(404);
    app.put(password_path("nope", "u1"))
        .token(&token)
        .json(body)
        .await
        .assert_status(404);

    password_login(&app, "jo", "old-secret", 200).await;

    Ok(())
}

#[laravel::test]
async fn creating_a_user_applies_the_password_policy(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    set_policy(&acme, "length(8)").await?;

    let response = app
        .post(users_path("acme"))
        .token(&token)
        .json(json!({ "username": "jo", "credentials": [{ "type": "password", "value": "short" }] }))
        .await;
    response.assert_status(400);
    assert!(
        response.json()["errorMessage"]
            .as_str()
            .expect("a message")
            .contains("length")
    );
    assert_eq!(
        UserEntity::query()
            .filter(UserEntity::username.eq("jo"))
            .count()
            .await?,
        0
    );

    app.post(users_path("acme"))
        .token(&token)
        .json(json!({ "username": "jo", "credentials": [{ "type": "password", "value": "long-enough" }] }))
        .await
        .assert_status(201);

    Ok(())
}

#[laravel::test]
async fn passwords_keep_their_surrounding_spaces(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = acme_with_login(&token, &app).await?;

    app.put(password_path("acme", "u1"))
        .token(&token)
        .json(json!({ "type": "password", "value": " pad secret " }))
        .await
        .assert_status(204);
    password_login(&app, "jo", " pad secret ", 200).await;
    password_login(&app, "jo", "pad secret", 401).await;

    set_policy(&acme, "length(5)").await?;
    app.post(users_path("acme"))
        .token(&token)
        .json(json!({ "username": "kim", "credentials": [{ "type": "password", "value": " ab " }] }))
        .await
        .assert_status(400);
    app.post(users_path("acme"))
        .token(&token)
        .json(json!({ "username": "kim", "enabled": true, "credentials": [{ "type": "password", "value": " abc " }] }))
        .await
        .assert_status(201);
    password_login(&app, "kim", " abc ", 200).await;

    Ok(())
}

#[laravel::test]
async fn blank_values_clear_a_field_and_a_blank_username_is_a_400(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    person(&acme, "jo", "jo@example.com", "Jo", "Doe").await?;

    app.put(user_path("acme", "id-jo"))
        .token(&token)
        .json(json!({ "email": "", "firstName": "", "attributes": { "k": [""] } }))
        .await
        .assert_status(204);

    let body = app.get(user_path("acme", "id-jo")).token(&token).await.json();
    assert!(body.get("email").is_none());
    assert!(body.get("firstName").is_none());
    assert_eq!(body["lastName"], "Doe");
    assert_eq!(body["attributes"]["k"], json!([""]));

    app.put(user_path("acme", "id-jo"))
        .token(&token)
        .json(json!({ "username": "" }))
        .await
        .assert_status(400);
    app.put(user_path("acme", "id-jo"))
        .token(&token)
        .json(json!({ "username": "  " }))
        .await
        .assert_status(400);
    app.post(users_path("acme"))
        .token(&token)
        .json(json!({ "username": "kim", "email": "" }))
        .await
        .assert_status(201);
    app.post(users_path("acme"))
        .token(&token)
        .json(json!({ "username": "lee", "email": "" }))
        .await
        .assert_status(201);

    Ok(())
}

#[laravel::test]
async fn a_nul_in_a_filter_or_path_is_never_a_500(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    user_row(&acme, "u1", "jo").await?;

    for query in [
        "username=a%00b",
        "search=a%00b",
        "q=k:a%00b",
        "idpAlias=a%00b",
        "idpUserId=a%00b",
        "email=a%00b",
    ] {
        app.get(format!("/admin/realms/acme/users?{query}"))
            .token(&token)
            .await
            .assert_status(400);
        app.get(format!("/admin/realms/acme/users/count?{query}"))
            .token(&token)
            .await
            .assert_status(400);
    }
    app.get("/admin/realms/acme/users/a%00b")
        .token(&token)
        .await
        .assert_status(404);
    app.get("/admin/realms/a%00b/users")
        .token(&token)
        .await
        .assert_status(404);

    Ok(())
}

#[laravel::test]
async fn a_user_logs_in_with_any_case_of_the_username(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    acme_with_login(&token, &app).await?;

    password_login(&app, "JO", "old-secret", 200).await;
    password_login(&app, " Jo ", "old-secret", 200).await;

    Ok(())
}
