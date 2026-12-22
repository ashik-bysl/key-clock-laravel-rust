use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use laravel::model::create;
use pbkdf2::pbkdf2_hmac;
use serde_json::{Value, json};
use sha2::Sha512;

use crate::models::Credential;

const ITERATIONS: u32 = 210_000;
const HASH_LENGTH: usize = 64;

pub fn hash_password(plain: &str, salt: &[u8], iterations: u32) -> Vec<u8> {
    let mut hash = vec![0u8; HASH_LENGTH];
    pbkdf2_hmac::<Sha512>(plain.as_bytes(), salt, iterations, &mut hash);

    hash
}

async fn hash_off_thread(plain: &str, salt: Vec<u8>, iterations: u32) -> laravel::Result<Vec<u8>> {
    let plain = plain.to_string();

    Ok(laravel::task::spawn_blocking(move || hash_password(&plain, &salt, iterations)).await?)
}

pub async fn set_password(user_id: &str, plain: &str) -> laravel::Result<()> {
    Credential::query()
        .filter(Credential::user_id.eq(user_id))
        .filter(Credential::r#type.eq("password"))
        .delete()
        .await?;

    let salt: [u8; 16] = rand::random();
    let hash = hash_off_thread(plain, salt.to_vec(), ITERATIONS).await?;

    let credential_data = json!({
        "hashIterations": ITERATIONS,
        "algorithm": "pbkdf2-sha512",
        "additionalParameters": {},
    })
    .to_string();
    let secret_data = json!({
        "value": STANDARD.encode(hash),
        "salt": STANDARD.encode(salt),
        "additionalParameters": {},
    })
    .to_string();

    create!(Credential {
        id: uuid::Uuid::new_v4().to_string(),
        r#type: "password",
        user_id: user_id,
        credential_data: credential_data,
        secret_data: secret_data,
        priority: 10,
    })
    .await?;

    Ok(())
}

pub async fn check_password(user_id: &str, plain: &str) -> laravel::Result<bool> {
    let credential = Credential::query()
        .filter(Credential::user_id.eq(user_id))
        .filter(Credential::r#type.eq("password"))
        .first()
        .await?;

    let Some(credential) = credential else {
        // Hash anyway so a missing credential takes as long as a wrong password...
        hash_off_thread(plain, b"unknown-user-salt".to_vec(), ITERATIONS).await?;

        return Ok(false);
    };

    Ok(matches(&credential, plain).await.unwrap_or(false))
}

async fn matches(credential: &Credential, plain: &str) -> Option<bool> {
    let params: Value = serde_json::from_str(credential.credential_data.as_deref()?).ok()?;
    let secret: Value = serde_json::from_str(credential.secret_data.as_deref()?).ok()?;

    let iterations = u32::try_from(params["hashIterations"].as_u64()?).ok()?;
    let salt = STANDARD.decode(secret["salt"].as_str()?).ok()?;
    let expected = STANDARD.decode(secret["value"].as_str()?).ok()?;

    let actual = hash_off_thread(plain, salt, iterations).await.ok()?;

    Some(constant_time_eq(&actual, &expected))
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |diff, (x, y)| diff | (x ^ y)) == 0
}
