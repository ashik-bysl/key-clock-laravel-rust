use app::actions::auth::seed::seed_admin;
use app::models::{KeycloakGroup, KeycloakRole, Realm, UserEntity};
use laravel::db::{self, values};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

const TOKEN_PATH: &str = "/realms/master/protocol/openid-connect/token";
const TOP: &str = " ";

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

async fn group_row(realm: &Realm, id: &str, name: &str, parent: &str) -> laravel::Result<KeycloakGroup> {
    create!(KeycloakGroup {
        id: id,
        name: name,
        parent_group: parent,
        realm_id: realm.id.clone()
    })
    .await
}

async fn group_attribute(group_id: &str, name: &str, value: &str) -> laravel::Result<()> {
    db::table("group_attribute")
        .insert(values! { id: uuid::Uuid::new_v4().to_string(), group_id: group_id, name: name, value: value })
        .await?;

    Ok(())
}

fn group_path(realm: &str, id: &str) -> String {
    format!("/admin/realms/{realm}/groups/{id}")
}

#[laravel::test]
async fn reading_a_group_requires_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.get("/admin/realms/master/groups/x").await.assert_status(401);

    Ok(())
}

#[laravel::test]
async fn an_admin_gets_a_group(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    group_row(&acme, "g1", "staff", TOP).await?;
    group_row(&acme, "g2", "ops", "g1").await?;
    group_row(&acme, "g3", "night", "g1").await?;
    group_attribute("g2", "region", "eu").await?;
    group_attribute("g2", "region", "us").await?;

    let top = app.get(group_path("acme", "g1")).token(&token).await;
    top.assert_status(200);
    let top = top.json();
    assert_eq!(top["id"], "g1");
    assert_eq!(top["name"], "staff");
    assert_eq!(top["path"], "/staff");
    assert_eq!(top["subGroupCount"], 2);
    assert!(top.get("parentId").is_none());
    assert_eq!(top["attributes"], json!({}));

    let child = app.get(group_path("acme", "g2")).token(&token).await.json();
    assert_eq!(child["path"], "/staff/ops");
    assert_eq!(child["parentId"], "g1");
    assert_eq!(child["subGroupCount"], 0);
    assert_eq!(child["attributes"]["region"].as_array().expect("two values").len(), 2);

    Ok(())
}

#[laravel::test]
async fn an_unknown_group_or_realm_is_a_404(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    group_row(&acme, "g1", "staff", TOP).await?;

    let response = app.get(group_path("acme", "nope")).token(&token).await;
    response.assert_status(404);
    assert_eq!(response.json()["errorMessage"], "Group not found.");

    let response = app.get(group_path("nope", "g1")).token(&token).await;
    response.assert_status(404);
    assert_eq!(response.json()["errorMessage"], "Realm not found.");

    app.get(group_path("acme", "a%00b"))
        .token(&token)
        .await
        .assert_status(404);

    Ok(())
}

#[laravel::test]
async fn a_group_of_another_realm_is_not_reachable(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;
    let other = realm_row("other").await?;
    group_row(&other, "g1", "staff", TOP).await?;

    app.get(group_path("acme", "g1")).token(&token).await.assert_status(404);
    app.get(group_path("other", "g1"))
        .token(&token)
        .await
        .assert_status(200);

    Ok(())
}

#[laravel::test]
async fn paths_escape_slashes(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    group_row(&acme, "g1", "a/b", TOP).await?;
    group_row(&acme, "g2", "c", "g1").await?;
    group_row(&acme, "g3", "d", "g2").await?;

    assert_eq!(
        app.get(group_path("acme", "g1")).token(&token).await.json()["path"],
        "/a~/b"
    );
    assert_eq!(
        app.get(group_path("acme", "g3")).token(&token).await.json()["path"],
        "/a~/b/c/d"
    );

    Ok(())
}

async fn names(app: &Application, token: &str, path: &str) -> Vec<String> {
    let response = app.get(path).token(token).await;
    response.assert_status(200);

    response
        .json()
        .as_array()
        .expect("an array")
        .iter()
        .map(|group| group["name"].as_str().expect("a name").to_string())
        .collect()
}

#[laravel::test]
async fn listing_and_counting_groups_require_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.get("/admin/realms/master/groups").await.assert_status(401);
    app.get("/admin/realms/master/groups/count").await.assert_status(401);

    Ok(())
}

#[laravel::test]
async fn an_admin_lists_top_level_groups(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    group_row(&acme, "g2", "zed", TOP).await?;
    group_row(&acme, "g1", "amy", TOP).await?;
    group_row(&acme, "g3", "kid", "g1").await?;
    group_row(&acme, "g4", "grandkid", "g3").await?;
    group_row(&other, "g5", "intruder", TOP).await?;

    assert_eq!(names(&app, &token, "/admin/realms/acme/groups").await, ["amy", "zed"]);

    let nested = app.get("/admin/realms/acme/groups").token(&token).await.json();
    assert_eq!(nested[0]["subGroupCount"], 1);
    assert_eq!(nested[0]["subGroups"][0]["name"], "kid");
    assert_eq!(nested[0]["subGroups"][0]["subGroups"][0]["name"], "grandkid");
    assert_eq!(nested[0]["subGroups"][0]["path"], "/amy/kid");
    assert!(nested[1].get("subGroups").is_none() || nested[1]["subGroups"] == json!([]));

    let flat = app
        .get("/admin/realms/acme/groups?populateHierarchy=false")
        .token(&token)
        .await
        .json();
    assert!(flat[0].get("subGroups").is_none());
    assert_eq!(flat[0]["subGroupCount"], 1);

    let uncounted = app
        .get("/admin/realms/acme/groups?subGroupsCount=false")
        .token(&token)
        .await
        .json();
    assert!(uncounted[0].get("subGroupCount").is_none());

    app.get("/admin/realms/nope/groups")
        .token(&token)
        .await
        .assert_status(404);

    Ok(())
}

#[laravel::test]
async fn brief_and_full_representations(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    group_row(&acme, "g1", "staff", TOP).await?;
    group_attribute("g1", "region", "eu").await?;

    let brief = app.get("/admin/realms/acme/groups").token(&token).await.json();
    assert!(brief[0].get("attributes").is_none());
    assert_eq!(brief[0]["path"], "/staff");

    let full = app
        .get("/admin/realms/acme/groups?briefRepresentation=false")
        .token(&token)
        .await
        .json();
    assert_eq!(full[0]["attributes"], json!({ "region": ["eu"] }));

    Ok(())
}

#[laravel::test]
async fn search_exact_and_q_filters(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    group_row(&acme, "g1", "ops", TOP).await?;
    group_row(&acme, "g2", "devops", "g1").await?;
    group_row(&acme, "g3", "sales", TOP).await?;
    group_attribute("g2", "team", "red").await?;
    group_attribute("g2", "tier", "gold").await?;
    group_attribute("g3", "team", "red").await?;
    let list = |query: &str| format!("/admin/realms/acme/groups?{query}");

    assert_eq!(names(&app, &token, &list("search=OPS")).await, ["devops", "ops"]);
    assert_eq!(names(&app, &token, &list("search=ops&exact=true")).await, ["ops"]);
    assert_eq!(
        names(&app, &token, &list("exact=true&search=OPS")).await,
        Vec::<String>::new()
    );
    assert_eq!(names(&app, &token, &list("q=team:red")).await, ["devops", "sales"]);
    assert_eq!(names(&app, &token, &list("q=team:red%20tier:gold")).await, ["devops"]);
    assert_eq!(names(&app, &token, &list("search=ops&q=team:red")).await, ["devops"]);

    let found = app.get(list("search=devops")).token(&token).await.json();
    assert_eq!(found[0]["path"], "/ops/devops");

    Ok(())
}

#[laravel::test]
async fn an_unparsable_q_pair_is_a_400(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;

    for query in ["q=novalue", "q=:x"] {
        let response = app
            .get(format!("/admin/realms/acme/groups?{query}"))
            .token(&token)
            .await;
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
        group_row(&acme, &format!("id-{name}"), name, TOP).await?;
    }
    let list = |query: &str| format!("/admin/realms/acme/groups?{query}");

    assert_eq!(names(&app, &token, &list("search=a_b")).await, ["a_b"]);
    assert_eq!(names(&app, &token, &list("search=%25")).await, ["100%"]);
    assert!(
        names(&app, &token, &list("search=%27%20OR%201%3D1%20--"))
            .await
            .is_empty()
    );
    for query in ["search=a%00b", "q=k:a%00b"] {
        app.get(list(query)).token(&token).await.assert_status(400);
    }

    app.get("/admin/realms/acme/groups/count?search=a%00b")
        .token(&token)
        .await
        .assert_status(400);

    Ok(())
}

#[laravel::test]
async fn paging_values_are_bounded(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    for index in 0..1005 {
        group_row(&acme, &format!("id-{index}"), &format!("g{index:04}"), TOP).await?;
    }
    let count = |query: &str| {
        let path = format!("/admin/realms/acme/groups?{query}");
        let app = &app;
        let token = &token;
        async move { names(app, token, &path).await.len() }
    };

    assert_eq!(count("first=1&max=2").await, 2);
    assert_eq!(count("").await, 100);
    assert_eq!(count("max=999999").await, 1000);
    assert_eq!(count("max=0").await, 100);
    assert_eq!(count("max=-5").await, 100);
    assert_eq!(count("max=abc").await, 100);
    assert_eq!(count("first=-1&max=3").await, 3);
    assert_eq!(count("first=1003&max=10").await, 2);
    assert_eq!(count("first=999999").await, 0);

    Ok(())
}

#[laravel::test]
async fn count_matches_the_list(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    group_row(&acme, "g1", "ops", TOP).await?;
    group_row(&acme, "g2", "devops", "g1").await?;
    group_row(&acme, "g3", "sales", TOP).await?;
    group_row(&other, "g4", "ops", TOP).await?;
    let count = |query: &str| format!("/admin/realms/acme/groups/count{query}");

    app.get(count(""))
        .token(&token)
        .await
        .assert_status(200)
        .assert_json(json!({ "count": 3 }));
    app.get(count("?top=true"))
        .token(&token)
        .await
        .assert_json(json!({ "count": 2 }));
    app.get(count("?search=ops"))
        .token(&token)
        .await
        .assert_json(json!({ "count": 2 }));
    app.get(count("?top=true&search=ops"))
        .token(&token)
        .await
        .assert_json(json!({ "count": 1 }));
    app.get("/admin/realms/nope/groups/count")
        .token(&token)
        .await
        .assert_status(404);

    Ok(())
}

fn groups_path(realm: &str) -> String {
    format!("/admin/realms/{realm}/groups")
}

fn children_path(realm: &str, id: &str) -> String {
    format!("/admin/realms/{realm}/groups/{id}/children")
}

fn location_id(response: &laravel::testing::TestResponse) -> String {
    response
        .header("Location")
        .expect("a Location header")
        .rsplit('/')
        .next()
        .expect("an id")
        .to_string()
}

#[laravel::test]
async fn creating_a_group_requires_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.post("/admin/realms/master/groups")
        .json(json!({ "name": "x" }))
        .await
        .assert_status(401);
    app.post("/admin/realms/master/groups/x/children")
        .json(json!({ "name": "x" }))
        .await
        .assert_status(401);
    app.get("/admin/realms/master/groups/x/children")
        .await
        .assert_status(401);

    Ok(())
}

#[laravel::test]
async fn an_admin_creates_a_group(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;

    let response = app
        .post(groups_path("acme"))
        .token(&token)
        .json(json!({
            "name": " staff ", "attributes": { "region": ["eu", "us"], "n": 5 },
            "subGroups": [{ "name": "ignored" }], "path": "/ignored", "realmRoles": ["ignored"]
        }))
        .await;
    response.assert_status(201);
    assert!(response.text().is_empty());

    let location = response.header("Location").expect("a Location header").to_string();
    let prefix = format!("{}/admin/realms/acme/groups/", laravel::config().app.url);
    assert!(location.starts_with(&prefix), "{location}");

    let body = app
        .get(group_path("acme", location.trim_start_matches(&prefix)))
        .token(&token)
        .await
        .json();
    assert_eq!(body["name"], "staff");
    assert_eq!(body["path"], "/staff");
    assert_eq!(body["subGroupCount"], 0);
    assert_eq!(body["attributes"]["n"], json!(["5"]));
    assert_eq!(body["attributes"]["region"], json!(["eu", "us"]));

    Ok(())
}

#[laravel::test]
async fn names_are_unique_among_siblings(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    group_row(&acme, "g1", "ops", TOP).await?;
    group_row(&acme, "g2", "dev", TOP).await?;
    group_row(&acme, "g3", "inner", "g1").await?;
    group_row(&other, "g4", "ops", TOP).await?;

    let response = app
        .post(groups_path("acme"))
        .token(&token)
        .json(json!({ "name": "ops" }))
        .await;
    response.assert_status(409);
    assert!(response.json()["errorMessage"].is_string());
    app.post(groups_path("acme"))
        .token(&token)
        .json(json!({ "name": "Ops" }))
        .await
        .assert_status(201);
    app.post(children_path("acme", "g1"))
        .token(&token)
        .json(json!({ "name": "inner" }))
        .await
        .assert_status(409);
    app.post(children_path("acme", "g2"))
        .token(&token)
        .json(json!({ "name": "inner" }))
        .await
        .assert_status(201);
    app.post(groups_path("other"))
        .token(&token)
        .json(json!({ "name": "new" }))
        .await
        .assert_status(201);
    assert_eq!(
        db::table("keycloak_group")
            .filter(db::col("name").eq("inner"))
            .count()
            .await?,
        2
    );

    Ok(())
}

#[laravel::test]
async fn invalid_bodies_are_rejected(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    group_row(&acme, "g1", "parent", TOP).await?;
    let long = "a".repeat(256);

    for body in [
        json!([]),
        json!({}),
        json!({ "name": "" }),
        json!({ "name": "   " }),
        json!({ "name": 5 }),
        json!({ "name": long }),
        json!({ "name": "a\u{0}b" }),
        json!({ "name": "a\nb" }),
        json!({ "name": "a", "attributes": [] }),
        json!({ "name": "a", "attributes": { "k": { "x": 1 } } }),
        json!({ "name": "a", "attributes": { "k": [long] } }),
        json!({ "name": "a", "id": 5 }),
    ] {
        for path in [groups_path("acme"), children_path("acme", "g1")] {
            let response = app.post(&path).token(&token).json(body.clone()).await;
            response.assert_status(400);
            assert!(response.json()["errorMessage"].is_string(), "no message for {body}");
        }
    }
    app.post(groups_path("acme"))
        .token(&token)
        .body("not json")
        .await
        .assert_status(400);
    assert_eq!(db::table("keycloak_group").count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn an_admin_adds_and_lists_children(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    group_row(&acme, "g1", "staff", TOP).await?;

    for name in ["zed", "amy", "kim"] {
        let response = app
            .post(children_path("acme", "g1"))
            .token(&token)
            .json(json!({ "name": name }))
            .await;
        response.assert_status(201);
        let child = app
            .get(group_path("acme", &location_id(&response)))
            .token(&token)
            .await
            .json();
        assert_eq!(child["parentId"], "g1");
        assert_eq!(child["path"], format!("/staff/{name}"));
    }
    let grandchild = app
        .post(children_path("acme", "g1"))
        .token(&token)
        .json(json!({ "name": "amy2" }))
        .await;
    grandchild.assert_status(201);
    app.post(children_path("acme", &location_id(&grandchild)))
        .token(&token)
        .json(json!({ "name": "deep" }))
        .await
        .assert_status(201);

    let list = |query: &str| format!("/admin/realms/acme/groups/g1/children{query}");
    assert_eq!(names(&app, &token, &list("")).await, ["amy", "amy2", "kim", "zed"]);
    assert_eq!(names(&app, &token, &list("?first=1&max=2")).await, ["amy2", "kim"]);
    assert_eq!(names(&app, &token, &list("?search=AMY")).await, ["amy", "amy2"]);
    assert_eq!(names(&app, &token, &list("?search=amy&exact=true")).await, ["amy"]);
    assert_eq!(names(&app, &token, &list("?search=a_y")).await, Vec::<String>::new());
    assert_eq!(names(&app, &token, &list("?max=-1")).await.len(), 4);
    app.get(list("?search=a%00b")).token(&token).await.assert_status(400);

    let brief = app.get(list("")).token(&token).await.json();
    assert!(brief[0].get("attributes").is_none());
    assert_eq!(brief[1]["subGroupCount"], 1);
    let uncounted = app
        .get(list("?subGroupsCount=false&briefRepresentation=false"))
        .token(&token)
        .await
        .json();
    assert!(uncounted[0].get("subGroupCount").is_none());
    assert!(uncounted[0].get("attributes").is_some());

    assert!(
        names(&app, &token, "/admin/realms/acme/groups/g1/children?search=deep")
            .await
            .is_empty()
    );
    app.get("/admin/realms/acme/groups/nope/children")
        .token(&token)
        .await
        .assert_status(404);
    app.get("/admin/realms/nope/groups/g1/children")
        .token(&token)
        .await
        .assert_status(404);

    Ok(())
}

#[laravel::test]
async fn an_existing_group_is_moved_by_id(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    group_row(&acme, "g1", "a", TOP).await?;
    group_row(&acme, "g2", "b", TOP).await?;
    group_row(&acme, "g3", "c", "g1").await?;
    group_row(&acme, "g4", "d", "g3").await?;

    let response = app
        .post(children_path("acme", "g2"))
        .token(&token)
        .json(json!({ "id": "g3" }))
        .await;
    response.assert_status(204);
    assert!(response.text().is_empty());
    assert_eq!(
        app.get(group_path("acme", "g3")).token(&token).await.json()["path"],
        "/b/c"
    );
    assert_eq!(
        app.get(group_path("acme", "g4")).token(&token).await.json()["path"],
        "/b/c/d"
    );
    assert_eq!(
        app.get(group_path("acme", "g1")).token(&token).await.json()["subGroupCount"],
        0
    );

    app.post(groups_path("acme"))
        .token(&token)
        .json(json!({ "id": "g4" }))
        .await
        .assert_status(204);
    let moved = app.get(group_path("acme", "g4")).token(&token).await.json();
    assert_eq!(moved["path"], "/d");
    assert!(moved.get("parentId").is_none());

    app.post(children_path("acme", "g2"))
        .token(&token)
        .json(json!({ "id": "g3" }))
        .await
        .assert_status(204);
    app.post(children_path("acme", "g2"))
        .token(&token)
        .json(json!({ "id": "nope" }))
        .await
        .assert_status(404);
    app.post(groups_path("acme"))
        .token(&token)
        .json(json!({ "id": "a%00b" }))
        .await
        .assert_status(404);

    group_row(&acme, "g5", "d", "g2").await?;
    app.post(groups_path("acme"))
        .token(&token)
        .json(json!({ "id": "g5" }))
        .await
        .assert_status(409);
    app.post(children_path("acme", "g1"))
        .token(&token)
        .json(json!({ "id": "g5", "name": "ignored" }))
        .await
        .assert_status(204);

    Ok(())
}

#[laravel::test]
async fn a_group_cannot_move_into_its_own_subtree(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    group_row(&acme, "g0", "root", TOP).await?;
    let mut parent = "g0".to_string();
    for depth in 1..=60 {
        let id = format!("g{depth}");
        group_row(&acme, &id, &format!("level{depth}"), &parent).await?;
        parent = id;
    }

    for target in ["g0", "g1", "g30", "g60"] {
        let response = app
            .post(children_path("acme", target))
            .token(&token)
            .json(json!({ "id": "g0" }))
            .await;
        response.assert_status(400);
        assert!(response.json()["errorMessage"].is_string());
    }
    app.post(children_path("acme", "g60"))
        .token(&token)
        .json(json!({ "id": "g30" }))
        .await
        .assert_status(400);

    assert_eq!(
        app.get(group_path("acme", "g0")).token(&token).await.json()["path"],
        "/root"
    );
    assert_eq!(
        app.get(group_path("acme", "g30")).token(&token).await.json()["parentId"],
        "g29"
    );
    app.post(children_path("acme", "g0"))
        .token(&token)
        .json(json!({ "id": "g60" }))
        .await
        .assert_status(204);

    Ok(())
}

#[laravel::test]
async fn a_group_of_another_realm_is_not_reachable_through_children_or_moves(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    group_row(&acme, "g1", "mine", TOP).await?;
    group_row(&other, "g2", "theirs", TOP).await?;
    group_row(&other, "g3", "kid", "g2").await?;

    app.get(children_path("acme", "g2"))
        .token(&token)
        .await
        .assert_status(404);
    app.post(children_path("acme", "g2"))
        .token(&token)
        .json(json!({ "name": "x" }))
        .await
        .assert_status(404);
    app.post(children_path("acme", "g1"))
        .token(&token)
        .json(json!({ "id": "g3" }))
        .await
        .assert_status(404);
    app.post(groups_path("acme"))
        .token(&token)
        .json(json!({ "id": "g3" }))
        .await
        .assert_status(404);

    let kid = app.get(group_path("other", "g3")).token(&token).await.json();
    assert_eq!(kid["parentId"], "g2");

    Ok(())
}

#[laravel::test]
async fn creating_a_group_in_an_unknown_realm_is_a_404(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;

    app.post(groups_path("nope"))
        .token(&token)
        .json(json!({ "name": "x" }))
        .await
        .assert_status(404);

    Ok(())
}

#[laravel::test]
async fn updating_a_group_requires_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.put("/admin/realms/master/groups/x")
        .json(json!({}))
        .await
        .assert_status(401);

    Ok(())
}

#[laravel::test]
async fn an_admin_updates_a_group(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    group_row(&acme, "g1", "staff", TOP).await?;
    group_row(&acme, "g2", "ops", "g1").await?;
    group_row(&acme, "g3", "kid", "g2").await?;
    group_attribute("g2", "old", "1").await?;

    app.put(group_path("acme", "g2"))
        .token(&token)
        .json(json!({ "id": "other", "name": " operations ", "subGroups": [{ "name": "ignored" }], "path": "/x" }))
        .await
        .assert_status(204);

    let body = app.get(group_path("acme", "g2")).token(&token).await.json();
    assert_eq!(body["id"], "g2");
    assert_eq!(body["name"], "operations");
    assert_eq!(body["path"], "/staff/operations");
    assert_eq!(body["parentId"], "g1");
    assert_eq!(body["subGroupCount"], 1);
    assert_eq!(body["attributes"], json!({ "old": ["1"] }));
    assert_eq!(
        app.get(group_path("acme", "g3")).token(&token).await.json()["path"],
        "/staff/operations/kid"
    );

    app.put(group_path("acme", "g2"))
        .token(&token)
        .json(json!({ "attributes": { "new": ["a", "b"] } }))
        .await
        .assert_status(204);
    let body = app.get(group_path("acme", "g2")).token(&token).await.json();
    assert_eq!(body["name"], "operations");
    assert_eq!(body["attributes"], json!({ "new": ["a", "b"] }));

    app.put(group_path("acme", "g2"))
        .token(&token)
        .json(json!({ "attributes": {} }))
        .await
        .assert_status(204);
    assert_eq!(
        app.get(group_path("acme", "g2")).token(&token).await.json()["attributes"],
        json!({})
    );

    Ok(())
}

#[laravel::test]
async fn names_are_unique_among_siblings_on_update(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    group_row(&acme, "g1", "ops", TOP).await?;
    group_row(&acme, "g2", "dev", TOP).await?;
    group_row(&acme, "g3", "ops", "g2").await?;

    app.put(group_path("acme", "g2"))
        .token(&token)
        .json(json!({ "name": "ops", "attributes": { "k": "v" } }))
        .await
        .assert_status(409);
    let body = app.get(group_path("acme", "g2")).token(&token).await.json();
    assert_eq!(body["name"], "dev");
    assert_eq!(body["attributes"], json!({}));

    app.put(group_path("acme", "g1"))
        .token(&token)
        .json(json!({ "name": "ops" }))
        .await
        .assert_status(204);
    app.put(group_path("acme", "g3"))
        .token(&token)
        .json(json!({ "name": "dev" }))
        .await
        .assert_status(204);

    Ok(())
}

#[laravel::test]
async fn invalid_update_bodies_are_rejected(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    group_row(&acme, "g1", "ops", TOP).await?;
    let long = "a".repeat(256);

    for body in [
        json!([]),
        json!({ "name": "" }),
        json!({ "name": "   " }),
        json!({ "name": 5 }),
        json!({ "name": long }),
        json!({ "name": "a\u{0}" }),
        json!({ "name": "renamed", "attributes": [] }),
        json!({ "name": "renamed", "attributes": { "k": { "x": 1 } } }),
    ] {
        let response = app.put(group_path("acme", "g1")).token(&token).json(body.clone()).await;
        response.assert_status(400);
        assert!(response.json()["errorMessage"].is_string(), "no message for {body}");
    }
    app.put(group_path("acme", "g1"))
        .token(&token)
        .body("not json")
        .await
        .assert_status(400);

    assert_eq!(
        app.get(group_path("acme", "g1")).token(&token).await.json()["name"],
        "ops"
    );

    Ok(())
}

#[laravel::test]
async fn updating_a_group_of_another_realm_or_an_unknown_group_is_a_404(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;
    let other = realm_row("other").await?;
    group_row(&other, "g1", "theirs", TOP).await?;

    app.put(group_path("acme", "g1"))
        .token(&token)
        .json(json!({ "name": "hacked" }))
        .await
        .assert_status(404);
    app.put(group_path("acme", "nope"))
        .token(&token)
        .json(json!({}))
        .await
        .assert_status(404);
    app.put(group_path("nope", "g1"))
        .token(&token)
        .json(json!({}))
        .await
        .assert_status(404);

    assert_eq!(
        app.get(group_path("other", "g1")).token(&token).await.json()["name"],
        "theirs"
    );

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
    create!(KeycloakRole {
        id: "role",
        name: "member",
        realm_id: realm.id.clone(),
        realm: realm.id.clone()
    })
    .await?;
    create!(UserEntity {
        id: "user",
        username: "jo",
        realm_id: realm.id.clone(),
        enabled: true,
        email_constraint: uuid::Uuid::new_v4().to_string()
    })
    .await?;

    Ok(())
}

/// A three-level tree `root > mid > leaf`, each group with an attribute, a role mapping, and the shared user as member.
async fn filled_tree(realm: &Realm, name: &str) -> laravel::Result<()> {
    let mut parent = TOP.to_string();

    for level in ["root", "mid", "leaf"] {
        let id = format!("{level}-{name}");
        group_row(realm, &id, &format!("{level}-{name}"), &parent).await?;
        group_attribute(&id, "k", "v").await?;
        db::table("group_role_mapping")
            .insert(values! { role_id: "role", group_id: id.clone() })
            .await?;
        db::table("user_group_membership")
            .insert(values! { group_id: id.clone(), user_id: "user" })
            .await?;
        db::table("fed_user_group_membership")
            .insert(values! { group_id: id.clone(), user_id: "fed", realm_id: realm.id.clone() })
            .await?;
        parent = id;
    }
    db::table("realm_default_groups")
        .insert(values! { realm_id: realm.id.clone(), group_id: format!("mid-{name}") })
        .await?;

    Ok(())
}

#[laravel::test]
async fn deleting_a_group_requires_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    app.delete("/admin/realms/master/groups/x").await.assert_status(401);

    Ok(())
}

#[laravel::test]
async fn deleting_a_group_removes_the_subtree_and_its_rows(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    shared_rows(&acme).await?;
    filled_tree(&acme, "keeper").await?;
    let before = snapshot().await?;
    filled_tree(&acme, "goner").await?;
    assert_ne!(snapshot().await?, before);

    app.delete(group_path("acme", "root-goner"))
        .token(&token)
        .await
        .assert_status(204);

    assert_eq!(snapshot().await?, before);
    for id in ["root-goner", "mid-goner", "leaf-goner"] {
        app.get(group_path("acme", id)).token(&token).await.assert_status(404);
    }
    app.get(group_path("acme", "leaf-keeper"))
        .token(&token)
        .await
        .assert_status(200);

    Ok(())
}

#[laravel::test]
async fn deleting_a_middle_group_keeps_its_ancestors(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    shared_rows(&acme).await?;
    filled_tree(&acme, "one").await?;

    app.delete(group_path("acme", "mid-one"))
        .token(&token)
        .await
        .assert_status(204);

    app.get(group_path("acme", "root-one"))
        .token(&token)
        .await
        .assert_status(200);
    assert_eq!(
        app.get(group_path("acme", "root-one")).token(&token).await.json()["subGroupCount"],
        0
    );
    app.get(group_path("acme", "leaf-one"))
        .token(&token)
        .await
        .assert_status(404);

    Ok(())
}

#[laravel::test]
async fn deleting_a_group_of_another_realm_or_an_unknown_group_is_a_404(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;
    let other = realm_row("other").await?;
    group_row(&other, "g1", "theirs", TOP).await?;

    app.delete(group_path("acme", "g1"))
        .token(&token)
        .await
        .assert_status(404);
    app.delete(group_path("acme", "nope"))
        .token(&token)
        .await
        .assert_status(404);
    app.delete(group_path("nope", "g1"))
        .token(&token)
        .await
        .assert_status(404);

    app.get(group_path("other", "g1"))
        .token(&token)
        .await
        .assert_status(200);

    Ok(())
}

#[laravel::test]
async fn deleting_a_realm_still_works_with_groups(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let before = snapshot().await?;
    let acme = realm_row("acme").await?;
    shared_rows(&acme).await?;
    filled_tree(&acme, "one").await?;

    app.delete("/admin/realms/acme").token(&token).await.assert_status(204);

    assert_eq!(snapshot().await?, before);

    Ok(())
}

#[laravel::test]
async fn the_hierarchy_has_a_depth_limit(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let mut parent = TOP.to_string();
    for depth in 1..=100 {
        let id = format!("d{depth}");
        group_row(&acme, &id, &format!("level{depth}"), &parent).await?;
        parent = id;
    }

    let response = app
        .post(children_path("acme", "d100"))
        .token(&token)
        .json(json!({ "name": "too-deep" }))
        .await;
    response.assert_status(400);
    assert!(response.json()["errorMessage"].is_string());
    app.post(children_path("acme", "d99"))
        .token(&token)
        .json(json!({ "name": "fits" }))
        .await
        .assert_status(201);

    group_row(&acme, "other-root", "other", TOP).await?;
    group_row(&acme, "other-kid", "kid", "other-root").await?;
    app.post(children_path("acme", "d99"))
        .token(&token)
        .json(json!({ "id": "other-root" }))
        .await
        .assert_status(400);
    app.post(children_path("acme", "d98"))
        .token(&token)
        .json(json!({ "id": "other-kid" }))
        .await
        .assert_status(204);
    assert_eq!(
        app.get(group_path("acme", "other-kid")).token(&token).await.json()["parentId"],
        "d98"
    );

    Ok(())
}

#[laravel::test]
async fn a_hierarchy_deeper_than_the_limit_does_not_crash_the_list(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let mut parent = TOP.to_string();
    for depth in 1..=1500 {
        let id = format!("d{depth}");
        group_row(&acme, &id, &format!("level{depth}"), &parent).await?;
        parent = id;
    }

    app.get("/admin/realms/acme/groups")
        .token(&token)
        .await
        .assert_status(200);
    app.get(group_path("acme", "d1500"))
        .token(&token)
        .await
        .assert_status(200);
    app.delete(group_path("acme", "d1"))
        .token(&token)
        .await
        .assert_status(204);
    assert_eq!(db::table("keycloak_group").count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn a_cycle_in_stored_data_cannot_hang_a_delete(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    group_row(&acme, "a", "a", "b").await?;
    group_row(&acme, "b", "b", "a").await?;

    app.delete(group_path("acme", "a"))
        .token(&token)
        .await
        .assert_status(204);
    app.get(group_path("acme", "a")).token(&token).await.assert_status(404);

    Ok(())
}

#[laravel::test]
async fn filtered_paging_is_stable_when_names_repeat(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    for index in 0..30 {
        group_row(&acme, &format!("p{index:02}"), &format!("parent{index:02}"), TOP).await?;
        group_row(&acme, &format!("g{index:02}"), "admins", &format!("p{index:02}")).await?;
    }
    let mut seen = Vec::new();
    for first in (0..30).step_by(7) {
        let page = app
            .get(format!("/admin/realms/acme/groups?search=admins&first={first}&max=7"))
            .token(&token)
            .await
            .json();
        seen.extend(
            page.as_array()
                .expect("an array")
                .iter()
                .map(|group| group["id"].as_str().expect("an id").to_string()),
        );
    }
    seen.sort();
    seen.dedup();

    assert_eq!(seen.len(), 30);

    Ok(())
}

#[laravel::test]
async fn the_number_of_q_pairs_is_capped(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    realm_row("acme").await?;
    let pairs = |count: usize| (0..count).map(|n| format!("k{n}:v")).collect::<Vec<_>>().join("%20");

    app.get(format!("/admin/realms/acme/groups?q={}", pairs(20)))
        .token(&token)
        .await
        .assert_status(200);
    app.get(format!("/admin/realms/acme/groups?q={}", pairs(21)))
        .token(&token)
        .await
        .assert_status(400);

    Ok(())
}
