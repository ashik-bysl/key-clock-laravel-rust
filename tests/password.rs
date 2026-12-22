use app::actions::auth::password::{check_password, hash_password, set_password};
use app::models::UserEntity;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn user(name: &str) -> laravel::Result<UserEntity> {
    create!(UserEntity {
        id: format!("user-{name}"),
        username: name
    })
    .await
}

#[test]
fn hash_password_matches_a_known_vector() {
    let hash = hash_password("secret", b"saltsalt", 1000);

    assert_eq!(
        STANDARD.encode(hash),
        "sm09rUzS3++3+cqsWziIoWFO8bEknKwJwGEvyD1ra4PcWJt5OiWFlM/BVv8ybJe4XW8qMpq33ecFrOaibNGiHA=="
    );
}

#[laravel::test]
async fn check_password_accepts_the_right_password(_app: Application) -> laravel::Result<()> {
    let user = user("alice").await?;
    set_password(&user.id, "correct horse").await?;

    assert!(check_password(&user.id, "correct horse").await?);

    Ok(())
}

#[laravel::test]
async fn check_password_rejects_a_wrong_password(_app: Application) -> laravel::Result<()> {
    let user = user("bob").await?;
    set_password(&user.id, "correct horse").await?;

    assert!(!check_password(&user.id, "wrong horse").await?);

    Ok(())
}

#[laravel::test]
async fn check_password_is_false_for_a_user_without_credentials(_app: Application) -> laravel::Result<()> {
    let user = user("carol").await?;

    assert!(!check_password(&user.id, "anything").await?);

    Ok(())
}
