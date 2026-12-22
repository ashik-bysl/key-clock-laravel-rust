use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

use super::keys::SigningKey;

#[derive(Serialize, Deserialize)]
pub struct AccessClaims {
    pub iss: String,
    pub sub: String,
    pub azp: String,
    pub exp: i64,
    pub iat: i64,
    pub jti: String,
    pub preferred_username: String,
    pub realm_access: RealmAccess,
}

#[derive(Serialize, Deserialize)]
pub struct RealmAccess {
    pub roles: Vec<String>,
}

pub fn issuer(realm_name: &str) -> String {
    format!("{}/realms/{realm_name}", laravel::config().app.url)
}

pub fn issue(key: &SigningKey, claims: &AccessClaims) -> laravel::Result<String> {
    let mut header = Header::new(Algorithm::RS256);
    header.kid = Some(key.kid.clone());

    let encoding_key = EncodingKey::from_rsa_pem(key.private_pem.as_bytes())?;

    Ok(jsonwebtoken::encode(&header, claims, &encoding_key)?)
}

pub fn verify(key: &SigningKey, issuer: &str, token: &str) -> Option<AccessClaims> {
    let mut validation = Validation::new(Algorithm::RS256);
    validation.leeway = 0;
    validation.set_issuer(&[issuer]);
    validation.set_required_spec_claims(&["exp", "iss"]);

    let decoding_key = DecodingKey::from_rsa_pem(key.public_pem.as_bytes()).ok()?;

    jsonwebtoken::decode::<AccessClaims>(token, &decoding_key, &validation)
        .ok()
        .map(|data| data.claims)
}
