use app::actions::auth::keys::{SigningKey, active_signing_key, create_signing_key};
use app::actions::auth::roles::realm_role_names;
use app::actions::auth::token::{AccessClaims, RealmAccess, issue, verify};
use app::models::{Component, ComponentConfig, KeycloakRole, Realm, UserEntity, UserRoleMapping};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use jsonwebtoken::{EncodingKey, Header};
use laravel::model::create;
use laravel::testing::prelude::*;

const ISSUER: &str = "http://localhost:8000/realms/master";

async fn realm(name: &str) -> laravel::Result<Realm> {
    create!(Realm {
        id: format!("realm-{name}"),
        name: name
    })
    .await
}

fn claims(issuer: &str, exp: i64) -> AccessClaims {
    AccessClaims {
        iss: issuer.to_string(),
        sub: "user-1".to_string(),
        azp: "admin-cli".to_string(),
        exp,
        iat: 1_700_000_000,
        jti: "jti-1".to_string(),
        preferred_username: "admin".to_string(),
        realm_access: RealmAccess {
            roles: vec!["admin".to_string()],
        },
    }
}

fn in_one_hour() -> i64 {
    jsonwebtoken::get_current_timestamp() as i64 + 3600
}

async fn key() -> laravel::Result<SigningKey> {
    let realm = realm("master").await?;

    create_signing_key(&realm.id).await
}

#[laravel::test]
async fn a_created_key_is_found_as_the_active_key(_app: Application) -> laravel::Result<()> {
    let realm = realm("master").await?;
    let created = create_signing_key(&realm.id).await?;

    let found = active_signing_key(&realm.id).await?.expect("an active key");

    assert_eq!(found.kid, created.kid);
    assert_eq!(found.public_pem, created.public_pem);

    Ok(())
}

#[laravel::test]
async fn a_realm_without_a_key_has_no_active_key(_app: Application) -> laravel::Result<()> {
    let realm = realm("empty").await?;

    assert!(active_signing_key(&realm.id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn an_issued_token_verifies(_app: Application) -> laravel::Result<()> {
    let key = key().await?;
    let token = issue(&key, &claims(ISSUER, in_one_hour()))?;

    let verified = verify(&key, ISSUER, &token).expect("a valid token");

    assert_eq!(verified.sub, "user-1");
    assert_eq!(verified.realm_access.roles, vec!["admin"]);

    Ok(())
}

#[laravel::test]
async fn a_token_from_another_key_is_rejected(_app: Application) -> laravel::Result<()> {
    let key = key().await?;
    let other = create_signing_key(&realm("other").await?.id).await?;
    let token = issue(&other, &claims(ISSUER, in_one_hour()))?;

    assert!(verify(&key, ISSUER, &token).is_none());

    Ok(())
}

#[laravel::test]
async fn an_expired_token_is_rejected(_app: Application) -> laravel::Result<()> {
    let key = key().await?;
    let token = issue(&key, &claims(ISSUER, 1_000))?;

    assert!(verify(&key, ISSUER, &token).is_none());

    Ok(())
}

#[laravel::test]
async fn a_token_for_another_issuer_is_rejected(_app: Application) -> laravel::Result<()> {
    let key = key().await?;
    let token = issue(&key, &claims("http://localhost:8000/realms/other", in_one_hour()))?;

    assert!(verify(&key, ISSUER, &token).is_none());

    Ok(())
}

#[laravel::test]
async fn algorithm_confusion_is_rejected(_app: Application) -> laravel::Result<()> {
    let key = key().await?;
    let claims = claims(ISSUER, in_one_hour());

    let hs256 = jsonwebtoken::encode(
        &Header::new(jsonwebtoken::Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(key.public_pem.as_bytes()).expect("hmac key"),
    )
    .expect("hs256 token");
    let payload = URL_SAFE_NO_PAD.encode(serde_json::to_vec(&claims).expect("claims json"));
    let none = format!("{}.{payload}.", URL_SAFE_NO_PAD.encode(r#"{"alg":"none","typ":"JWT"}"#));

    assert!(verify(&key, ISSUER, &hs256).is_none());
    assert!(verify(&key, ISSUER, &none).is_none());

    Ok(())
}

#[laravel::test]
async fn realm_role_names_lists_mapped_realm_roles(_app: Application) -> laravel::Result<()> {
    let realm = realm("master").await?;
    let user = create!(UserEntity {
        id: "user-1",
        username: "admin",
        realm_id: realm.id.clone()
    })
    .await?;
    let admin = create!(KeycloakRole {
        id: "role-admin",
        name: "admin",
        realm_id: realm.id.clone()
    })
    .await?;
    let other = create!(KeycloakRole {
        id: "role-other",
        name: "other",
        realm_id: realm.id.clone()
    })
    .await?;
    create!(UserRoleMapping {
        role_id: admin.id.clone(),
        user_id: user.id.clone()
    })
    .await?;
    let _ = other;

    assert_eq!(realm_role_names(&user.id).await?, vec!["admin"]);

    Ok(())
}

#[laravel::test]
async fn the_issuer_is_built_from_the_app_url(_app: Application) {
    let expected = format!("{}/realms/master", laravel::config().app.url);

    assert_eq!(app::actions::auth::token::issuer("master"), expected);
}

#[laravel::test]
async fn equal_priority_keys_pick_the_same_key_every_time(_app: Application) -> laravel::Result<()> {
    let realm = realm("master").await?;
    let first = create_signing_key(&realm.id).await?;
    let smallest = "00000000-0000-0000-0000-000000000000";

    create!(Component {
        id: smallest,
        name: "rsa-generated",
        parent_id: realm.id.clone(),
        provider_id: "rsa-generated",
        provider_type: "org.keycloak.keys.KeyProvider",
        realm_id: realm.id.clone(),
    })
    .await?;
    for (name, value) in [
        ("privateKey", first.private_pem.as_str()),
        ("publicKey", first.public_pem.as_str()),
        ("priority", "100"),
        ("active", "true"),
        ("enabled", "true"),
    ] {
        create!(ComponentConfig {
            id: uuid::Uuid::new_v4().to_string(),
            component_id: smallest,
            name: name,
            value: value,
        })
        .await?;
    }

    assert_eq!(active_signing_key(&realm.id).await?.expect("a key").kid, smallest);

    Ok(())
}

#[laravel::test]
async fn component_config_values_are_not_serialized(_app: Application) -> laravel::Result<()> {
    let key = key().await?;
    let config = ComponentConfig::query()
        .filter(ComponentConfig::component_id.eq(key.kid.as_str()))
        .filter(ComponentConfig::name.eq("privateKey"))
        .first()
        .await?
        .expect("a private key row");

    let json = serde_json::to_value(&config).expect("serializes");

    assert!(json.get("value").is_none());

    Ok(())
}
