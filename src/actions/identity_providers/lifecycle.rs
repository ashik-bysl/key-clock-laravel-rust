use laravel::db::{self, col, values};
use laravel::model::create;

use super::representation::{MASK, ProviderInput, is_secret, provider_in_realm};
use crate::actions::realms::lifecycle::lock_realm;
use crate::models::IdentityProvider;

pub enum ProviderOutcome {
    Saved(String),
    AliasUsed,
    SecretNeeded,
    NotFound,
}

/// Settings that say where the secret is sent; a masked secret cannot be kept when one of them changes.
const DESTINATION_KEYS: &[&str] = &[
    "clientId",
    "clientAuthMethod",
    "issuer",
    "tokenUrl",
    "authorizationUrl",
    "jwksUrl",
    "userInfoUrl",
    "logoutUrl",
    "singleSignOnServiceUrl",
    "singleLogoutServiceUrl",
    "metadataDescriptorUrl",
];

pub async fn create_provider(realm_id: &str, input: &ProviderInput) -> laravel::Result<ProviderOutcome> {
    db::transaction(async |_| {
        if !lock_realm(realm_id).await? {
            return Ok(ProviderOutcome::NotFound);
        }

        if provider_in_realm(realm_id, &input.alias).await?.is_some() {
            return Ok(ProviderOutcome::AliasUsed);
        }

        let provider = create!(IdentityProvider {
            internal_id: uuid::Uuid::new_v4().to_string(),
            enabled: input.enabled,
            provider_alias: input.alias.as_str(),
            provider_id: input.provider_id.as_str(),
            store_token: input.store_token,
            authenticate_by_default: input.authenticate_by_default,
            realm_id: realm_id,
            add_token_role: input.add_token_role,
            trust_email: input.trust_email,
            provider_display_name: input.display_name.as_deref(),
            link_only: input.link_only
        })
        .await?;

        insert_config(&provider.internal_id, input, &[]).await?;

        Ok(ProviderOutcome::Saved(input.alias.clone()))
    })
    .await
}

/// Replaces the provider's fields and whole config; a new alias moves its mappers and user links.
pub async fn update_provider(realm_id: &str, alias: &str, input: &ProviderInput) -> laravel::Result<ProviderOutcome> {
    db::transaction(async |_| {
        if !lock_realm(realm_id).await? {
            return Ok(ProviderOutcome::NotFound);
        }

        let Some(provider) = provider_in_realm(realm_id, alias).await? else {
            return Ok(ProviderOutcome::NotFound);
        };

        if input.alias != alias && provider_in_realm(realm_id, &input.alias).await?.is_some() {
            return Ok(ProviderOutcome::AliasUsed);
        }

        let stored = stored_config(&provider.internal_id).await?;

        if keeps_a_secret_for_a_new_destination(input, &stored) {
            return Ok(ProviderOutcome::SecretNeeded);
        }

        db::table("identity_provider")
            .filter(col("internal_id").eq(provider.internal_id.as_str()))
            .update(values! {
                provider_alias: input.alias.as_str(),
                provider_display_name: input.display_name.as_deref(),
                enabled: input.enabled,
                trust_email: input.trust_email,
                store_token: input.store_token,
                add_token_role: input.add_token_role,
                authenticate_by_default: input.authenticate_by_default,
                link_only: input.link_only
            })
            .await?;

        if input.alias != alias {
            db::table("identity_provider_mapper")
                .filter(col("realm_id").eq(realm_id))
                .filter(col("idp_alias").eq(alias))
                .update(values! { idp_alias: input.alias.as_str() })
                .await?;
            db::table("federated_identity")
                .filter(col("realm_id").eq(realm_id))
                .filter(col("identity_provider").eq(alias))
                .update(values! { identity_provider: input.alias.as_str() })
                .await?;
        }

        db::table("identity_provider_config")
            .filter(col("identity_provider_id").eq(provider.internal_id.as_str()))
            .delete()
            .await?;
        insert_config(&provider.internal_id, input, &stored).await?;

        Ok(ProviderOutcome::Saved(input.alias.clone()))
    })
    .await
}

/// Deletes the provider with its config, mappers and the user links of its alias in this realm.
pub async fn delete_provider(realm_id: &str, alias: &str) -> laravel::Result<bool> {
    db::transaction(async |_| {
        if !lock_realm(realm_id).await? {
            return Ok(false);
        }

        let Some(provider) = provider_in_realm(realm_id, alias).await? else {
            return Ok(false);
        };

        let mappers: Vec<String> = db::table("identity_provider_mapper")
            .filter(col("realm_id").eq(realm_id))
            .filter(col("idp_alias").eq(alias))
            .pluck("id")
            .await?;

        for chunk in mappers.chunks(1000) {
            db::table("idp_mapper_config")
                .filter(col("idp_mapper_id").is_in(chunk))
                .delete()
                .await?;
            db::table("identity_provider_mapper")
                .filter(col("id").is_in(chunk))
                .delete()
                .await?;
        }

        db::table("federated_identity")
            .filter(col("realm_id").eq(realm_id))
            .filter(col("identity_provider").eq(alias))
            .delete()
            .await?;
        db::table("identity_provider_config")
            .filter(col("identity_provider_id").eq(provider.internal_id.as_str()))
            .delete()
            .await?;
        db::table("identity_provider")
            .filter(col("internal_id").eq(provider.internal_id.as_str()))
            .delete()
            .await?;

        Ok(true)
    })
    .await
}

async fn stored_config(provider_id: &str) -> laravel::Result<Vec<(String, String)>> {
    #[derive(db::FromRow)]
    struct Config {
        name: String,
        value: Option<String>,
    }

    let rows: Vec<Config> = db::table("identity_provider_config")
        .filter(col("identity_provider_id").eq(provider_id))
        .get()
        .await?;

    Ok(rows
        .into_iter()
        .filter_map(|row| row.value.map(|value| (row.name, value)))
        .collect())
}

fn keeps_a_secret_for_a_new_destination(input: &ProviderInput, stored: &[(String, String)]) -> bool {
    let keeps_one = input
        .config
        .iter()
        .any(|(name, value)| is_secret(name) && value == MASK && stored.iter().any(|(key, _)| key == name));

    let value_in = |config: &[(String, String)], key: &str| {
        config
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value.clone())
    };

    keeps_one
        && DESTINATION_KEYS
            .iter()
            .any(|key| value_in(&input.config, key) != value_in(stored, key))
}

/// Stores the config; a masked secret keeps the value it had.
async fn insert_config(provider_id: &str, input: &ProviderInput, stored: &[(String, String)]) -> laravel::Result<()> {
    for (name, value) in &input.config {
        let value = if is_secret(name) && value == MASK {
            match stored.iter().find(|(key, _)| key == name) {
                Some((_, old)) => old.as_str(),
                None => continue,
            }
        } else {
            value.as_str()
        };

        db::table("identity_provider_config")
            .insert(values! { identity_provider_id: provider_id, name: name.as_str(), value: value })
            .await?;
    }

    Ok(())
}
