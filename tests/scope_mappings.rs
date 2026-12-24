use app::actions::auth::seed::seed_admin;
use app::models::{Client, ClientScope, KeycloakGroup, KeycloakRole, Realm};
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

async fn client_row(realm: &Realm, id: &str, client_id: &str) -> laravel::Result<Client> {
    create!(Client {
        id: id,
        client_id: client_id,
        realm_id: realm.id.clone(),
        enabled: true,
        protocol: "openid-connect"
    })
    .await
}

async fn scope_row(realm: &Realm, id: &str, name: &str) -> laravel::Result<ClientScope> {
    create!(ClientScope {
        id: id,
        name: name,
        realm_id: realm.id.clone(),
        protocol: "openid-connect"
    })
    .await
}

async fn role_row(realm: &Realm, id: &str, name: &str) -> laravel::Result<KeycloakRole> {
    create!(KeycloakRole {
        id: id,
        name: name,
        realm_id: realm.id.clone(),
        realm: realm.id.clone(),
        client_realm_constraint: realm.id.clone()
    })
    .await
}

async fn client_role_row(realm: &Realm, client: &str, id: &str, name: &str) -> laravel::Result<KeycloakRole> {
    create!(KeycloakRole {
        id: id,
        name: name,
        client_role: true,
        client: client,
        realm_id: realm.id.clone(),
        client_realm_constraint: client
    })
    .await
}

async fn map_to_client(client: &str, role: &str) -> laravel::Result<()> {
    db::table("scope_mapping")
        .insert(values! { client_id: client, role_id: role })
        .await?;

    Ok(())
}

async fn map_to_scope(scope: &str, role: &str) -> laravel::Result<()> {
    db::table("client_scope_role_mapping")
        .insert(values! { scope_id: scope, role_id: role })
        .await?;

    Ok(())
}

async fn composite(parent: &str, child: &str) -> laravel::Result<()> {
    db::table("composite_role")
        .insert(values! { composite: parent, child_role: child })
        .await?;

    Ok(())
}

fn names(roles: &Value) -> Vec<String> {
    roles
        .as_array()
        .expect("a list")
        .iter()
        .map(|role| role["name"].as_str().expect("a name").to_string())
        .collect()
}

fn sorted(mut names: Vec<String>) -> Vec<String> {
    names.sort();
    names
}

async fn mapped_names(app: &Application, token: &str, path: &str) -> Vec<String> {
    let response = app.get(path).token(token).await;
    response.assert_status(200);

    names(&response.json())
}

/// Every route family that serves the scope mappings of one owner: (path prefix, owner is a client).
const OWNERS: [(&str, bool); 3] = [
    ("/admin/realms/acme/clients/o1", true),
    ("/admin/realms/acme/client-scopes/o1", false),
    ("/admin/realms/acme/client-templates/o1", false),
];

const READS: [&str; 7] = [
    "scope-mappings",
    "scope-mappings/realm",
    "scope-mappings/realm/available",
    "scope-mappings/realm/composite",
    "scope-mappings/clients/c2",
    "scope-mappings/clients/c2/available",
    "scope-mappings/clients/c2/composite",
];

#[laravel::test]
async fn scope_mapping_routes_require_a_token(app: Application) -> laravel::Result<()> {
    seed_admin("password").await?;

    for (prefix, _) in OWNERS {
        for read in READS {
            app.get(format!("{prefix}/{read}")).await.assert_status(401);
        }
    }

    Ok(())
}

#[laravel::test]
async fn an_admin_lists_all_scope_mappings(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "o1", "owner").await?;
    client_row(&acme, "o2", "empty").await?;
    scope_row(&acme, "o1", "owner scope").await?;
    scope_row(&acme, "s2", "empty scope").await?;
    client_row(&acme, "c2", "shop").await?;
    client_row(&acme, "c3", "blog").await?;
    role_row(&acme, "r1", "viewer").await?;
    role_row(&acme, "r2", "editor").await?;
    role_row(&acme, "r3", "unmapped").await?;
    client_role_row(&acme, "c2", "cr1", "sell").await?;
    client_role_row(&acme, "c2", "cr2", "audit").await?;
    client_role_row(&acme, "c3", "cr3", "post").await?;

    for role in ["r1", "r2", "cr1", "cr2", "cr3"] {
        map_to_client("o1", role).await?;
        map_to_scope("o1", role).await?;
    }

    for (prefix, _) in OWNERS {
        let response = app.get(format!("{prefix}/scope-mappings")).token(&token).await;
        response.assert_status(200);
        let body = response.json();

        assert_eq!(names(&body["realmMappings"]), ["editor", "viewer"], "{prefix}");
        assert_eq!(body["realmMappings"][1]["id"], "r1");
        assert_eq!(names(&body["clientMappings"]["shop"]["mappings"]), ["audit", "sell"]);
        assert_eq!(body["clientMappings"]["shop"]["id"], "c2");
        assert_eq!(body["clientMappings"]["shop"]["client"], "shop");
        assert_eq!(names(&body["clientMappings"]["blog"]["mappings"]), ["post"]);
    }

    for path in [
        "/admin/realms/acme/clients/o2/scope-mappings",
        "/admin/realms/acme/client-scopes/s2/scope-mappings",
        "/admin/realms/acme/client-templates/s2/scope-mappings",
    ] {
        let response = app.get(path).token(&token).await;
        response.assert_status(200);
        assert_eq!(response.json(), json!({}), "{path}");
    }

    Ok(())
}

#[laravel::test]
async fn an_admin_lists_scope_roles_per_level(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "o1", "owner").await?;
    scope_row(&acme, "o1", "owner scope").await?;
    client_row(&acme, "c2", "shop").await?;
    client_row(&acme, "c3", "blog").await?;
    role_row(&acme, "r1", "viewer").await?;
    role_row(&acme, "r2", "editor").await?;
    client_role_row(&acme, "c2", "cr1", "sell").await?;
    client_role_row(&acme, "c2", "cr2", "audit").await?;
    client_role_row(&acme, "c3", "cr3", "post").await?;
    map_to_client("o1", "r1").await?;
    map_to_client("o1", "r2").await?;
    map_to_client("o1", "cr2").await?;
    map_to_scope("o1", "r1").await?;
    map_to_scope("o1", "cr1").await?;
    map_to_scope("o1", "cr2").await?;

    let expected = [
        ("/admin/realms/acme/clients/o1", vec!["editor", "viewer"], vec!["audit"]),
        (
            "/admin/realms/acme/client-scopes/o1",
            vec!["viewer"],
            vec!["audit", "sell"],
        ),
        (
            "/admin/realms/acme/client-templates/o1",
            vec!["viewer"],
            vec!["audit", "sell"],
        ),
    ];

    for (prefix, realm_roles, client_roles) in expected {
        let realm = mapped_names(&app, &token, &format!("{prefix}/scope-mappings/realm")).await;
        assert_eq!(realm, realm_roles, "{prefix}");

        let client = mapped_names(&app, &token, &format!("{prefix}/scope-mappings/clients/c2")).await;
        assert_eq!(client, client_roles, "{prefix}");

        let other = mapped_names(&app, &token, &format!("{prefix}/scope-mappings/clients/c3")).await;
        assert!(other.is_empty(), "{prefix}");
    }

    Ok(())
}

#[laravel::test]
async fn effective_scope_roles_follow_composites(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "o1", "owner").await?;
    scope_row(&acme, "o1", "owner scope").await?;
    client_row(&acme, "c2", "shop").await?;
    for (id, name) in [
        ("direct", "direct"),
        ("child", "child"),
        ("grandchild", "grandchild"),
        ("group-role", "group-role"),
        ("via-client", "via-client"),
        ("unrelated", "unrelated"),
    ] {
        role_row(&acme, id, name).await?;
    }
    client_role_row(&acme, "c2", "cr1", "sell").await?;
    client_role_row(&acme, "c2", "cr2", "audit").await?;
    composite("direct", "child").await?;
    composite("direct", "grandchild").await?;
    composite("child", "grandchild").await?;
    composite("grandchild", "cr1").await?;
    composite("cr1", "via-client").await?;
    create!(KeycloakGroup {
        id: "g1",
        name: "team",
        realm_id: acme.id.clone(),
        parent_group: " "
    })
    .await?;
    db::table("group_role_mapping")
        .insert(values! { role_id: "group-role", group_id: "g1" })
        .await?;

    map_to_client("o1", "direct").await?;
    map_to_scope("o1", "direct").await?;

    for (prefix, _) in OWNERS {
        let realm = sorted(mapped_names(&app, &token, &format!("{prefix}/scope-mappings/realm/composite")).await);
        assert_eq!(realm, ["child", "direct", "grandchild", "via-client"], "{prefix}");

        let available = sorted(mapped_names(&app, &token, &format!("{prefix}/scope-mappings/realm/available")).await);
        assert_eq!(available, ["group-role", "unrelated"], "{prefix}");

        let client = mapped_names(&app, &token, &format!("{prefix}/scope-mappings/clients/c2/composite")).await;
        assert_eq!(client, ["sell"], "{prefix}");

        let client_available =
            mapped_names(&app, &token, &format!("{prefix}/scope-mappings/clients/c2/available")).await;
        assert_eq!(client_available, ["audit"], "{prefix}");

        let brief = app
            .get(format!("{prefix}/scope-mappings/realm/composite"))
            .token(&token)
            .await
            .json();
        assert!(brief[0].get("attributes").is_none());
        let full = app
            .get(format!(
                "{prefix}/scope-mappings/realm/composite?briefRepresentation=false"
            ))
            .token(&token)
            .await
            .json();
        assert!(full[0].get("attributes").is_some());
    }

    Ok(())
}

#[laravel::test]
async fn a_stored_cycle_does_not_hang_the_effective_scope_roles(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    scope_row(&acme, "o1", "owner scope").await?;
    for id in ["a", "b", "c"] {
        role_row(&acme, id, id).await?;
    }
    map_to_scope("o1", "a").await?;
    composite("a", "b").await?;
    composite("b", "c").await?;
    composite("c", "a").await?;

    let path = "/admin/realms/acme/client-scopes/o1/scope-mappings/realm";
    assert_eq!(
        sorted(mapped_names(&app, &token, &format!("{path}/composite")).await),
        ["a", "b", "c"]
    );
    assert!(
        mapped_names(&app, &token, &format!("{path}/available"))
            .await
            .is_empty()
    );

    Ok(())
}

#[laravel::test]
async fn client_and_scope_mappings_stay_apart(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    client_row(&acme, "same", "owner").await?;
    scope_row(&acme, "same", "owner scope").await?;
    role_row(&acme, "r1", "for-client").await?;
    role_row(&acme, "r2", "for-scope").await?;
    map_to_client("same", "r1").await?;
    map_to_scope("same", "r2").await?;

    let client = mapped_names(&app, &token, "/admin/realms/acme/clients/same/scope-mappings/realm").await;
    assert_eq!(client, ["for-client"]);
    let scope = mapped_names(
        &app,
        &token,
        "/admin/realms/acme/client-scopes/same/scope-mappings/realm",
    )
    .await;
    assert_eq!(scope, ["for-scope"]);

    Ok(())
}

#[laravel::test]
async fn foreign_and_mismatched_owners_are_404_on_reads(app: Application) -> laravel::Result<()> {
    let token = admin_token(&app).await?;
    let acme = realm_row("acme").await?;
    let other = realm_row("other").await?;
    client_row(&acme, "c1", "mine").await?;
    client_row(&acme, "c2", "shop").await?;
    client_row(&other, "c9", "outsider").await?;
    scope_row(&acme, "s1", "profile").await?;
    scope_row(&other, "s9", "outsider scope").await?;

    for read in READS {
        for (path, message) in [
            ("clients/c9", "Client not found."),
            ("clients/s1", "Client not found."),
            ("clients/%00", "Client not found."),
            ("client-scopes/c1", "Client scope not found."),
            ("client-scopes/s9", "Client scope not found."),
            ("client-templates/c1", "Client scope not found."),
            ("client-templates/%00", "Client scope not found."),
        ] {
            let response = app.get(format!("/admin/realms/acme/{path}/{read}")).token(&token).await;
            response.assert_status(404);
            assert_eq!(response.json()["errorMessage"], message, "{path} {read}");
        }

        let missing = app
            .get(format!("/admin/realms/missing/clients/c1/{read}"))
            .token(&token)
            .await;
        missing.assert_status(404);
        assert_eq!(missing.json()["errorMessage"], "Realm not found.");
    }

    for prefix in [
        "/admin/realms/acme/clients/c1",
        "/admin/realms/acme/client-scopes/s1",
        "/admin/realms/acme/client-templates/s1",
    ] {
        for level in ["c9", "s1", "%00", "missing"] {
            for suffix in ["", "/available", "/composite"] {
                let response = app
                    .get(format!("{prefix}/scope-mappings/clients/{level}{suffix}"))
                    .token(&token)
                    .await;
                response.assert_status(404);
                assert_eq!(
                    response.json()["errorMessage"],
                    "Client not found.",
                    "{prefix} {level}{suffix}"
                );
            }
        }
    }

    Ok(())
}
