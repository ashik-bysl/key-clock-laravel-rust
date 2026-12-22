use app::actions::auth::seed::seed_admin;
use app::models::{KeycloakGroup, Realm};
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
