use laravel::model::create;
use rsa::PrivateKey;
use rsa::pkcs8::{EncodePrivateKey, EncodePublicKey, LineEnding};

use crate::models::{Component, ComponentConfig};

const PROVIDER_ID: &str = "rsa-generated";
const PROVIDER_TYPE: &str = "org.keycloak.keys.KeyProvider";

pub struct SigningKey {
    pub kid: String,
    pub private_pem: String,
    pub public_pem: String,
}

pub async fn create_signing_key(realm_id: &str) -> laravel::Result<SigningKey> {
    let private_key =
        PrivateKey::new(&mut rand::rng(), 2048).map_err(|error| laravel::Error::msg(error.to_string()))?;
    let private_pem = private_key
        .to_pkcs8_pem(LineEnding::LF)
        .map_err(|error| laravel::Error::msg(error.to_string()))?
        .to_string();
    let public_pem = private_key
        .to_public_key()
        .to_public_key_pem(LineEnding::LF)
        .map_err(|error| laravel::Error::msg(error.to_string()))?;

    let kid = uuid::Uuid::new_v4().to_string();

    create!(Component {
        id: kid.clone(),
        name: PROVIDER_ID,
        parent_id: realm_id,
        provider_id: PROVIDER_ID,
        provider_type: PROVIDER_TYPE,
        realm_id: realm_id,
    })
    .await?;

    for (name, value) in [
        ("privateKey", private_pem.as_str()),
        ("publicKey", public_pem.as_str()),
        ("priority", "100"),
        ("active", "true"),
        ("enabled", "true"),
    ] {
        create!(ComponentConfig {
            id: uuid::Uuid::new_v4().to_string(),
            component_id: kid.clone(),
            name: name,
            value: value,
        })
        .await?;
    }

    Ok(SigningKey {
        kid,
        private_pem,
        public_pem,
    })
}

pub async fn active_signing_key(realm_id: &str) -> laravel::Result<Option<SigningKey>> {
    let components = Component::query()
        .filter(Component::realm_id.eq(realm_id))
        .filter(Component::provider_id.eq(PROVIDER_ID))
        .filter(Component::provider_type.eq(PROVIDER_TYPE))
        .order_by(Component::id)
        .get()
        .await?;

    let mut best: Option<(i64, SigningKey)> = None;

    for component in components {
        let configs = ComponentConfig::query()
            .filter(ComponentConfig::component_id.eq(component.id.as_str()))
            .get()
            .await?;
        let setting = |name: &str| {
            configs
                .iter()
                .find(|config| config.name == name)
                .and_then(|config| config.value.clone())
        };

        if setting("active").as_deref() != Some("true") || setting("enabled").as_deref() != Some("true") {
            continue;
        }

        let (Some(private_pem), Some(public_pem)) = (setting("privateKey"), setting("publicKey")) else {
            continue;
        };
        let priority = setting("priority").and_then(|value| value.parse().ok()).unwrap_or(0);

        if best.as_ref().is_none_or(|(current, _)| priority > *current) {
            best = Some((
                priority,
                SigningKey {
                    kid: component.id,
                    private_pem,
                    public_pem,
                },
            ));
        }
    }

    Ok(best.map(|(_, key)| key))
}
