use std::collections::HashMap;

use laravel::db::{self, col};
use serde_json::{Map, Value, json};

use crate::actions::groups::search::page;
use crate::models::IdentityProvider;

pub const MASK: &str = "**********";

pub fn is_secret(key: &str) -> bool {
    key.to_lowercase().contains("secret")
}

pub async fn provider_in_realm(realm_id: &str, alias: &str) -> laravel::Result<Option<IdentityProvider>> {
    if alias.contains('\0') {
        return Ok(None);
    }

    IdentityProvider::query()
        .filter(IdentityProvider::realm_id.eq(realm_id))
        .filter(IdentityProvider::provider_alias.eq(alias))
        .first()
        .await
}

/// The providers of the realm ordered by alias then id, filtered and paged.
pub async fn find(
    realm_id: &str,
    search: Option<&str>,
    provider_type: Option<&str>,
    first: Option<i64>,
    max: Option<i64>,
) -> laravel::Result<Result<Vec<IdentityProvider>, String>> {
    if [search, provider_type].iter().flatten().any(|text| text.contains('\0')) {
        return Ok(Err("Filter values cannot contain NUL.".to_string()));
    }

    let mut query = IdentityProvider::query().filter(IdentityProvider::realm_id.eq(realm_id));

    if let Some(search) = search.filter(|search| !search.is_empty()) {
        query = query.filter(col("provider_alias").contains(search));
    }

    if let Some(provider_type) = provider_type.filter(|text| !text.is_empty()) {
        query = query.filter(IdentityProvider::provider_id.eq(provider_type));
    }

    let (first, max) = page(first, max);
    let providers = query
        .order_by("provider_alias")
        .order_by("internal_id")
        .offset(first as u64)
        .limit(max as u64)
        .get()
        .await?;

    Ok(Ok(providers))
}

pub async fn provider_json(provider: &IdentityProvider, brief: bool) -> laravel::Result<Value> {
    providers_json(std::slice::from_ref(provider), brief)
        .await
        .map(|mut providers| providers.remove(0))
}

/// Renders providers in the given order, with one query for all their configs unless brief.
pub async fn providers_json(providers: &[IdentityProvider], brief: bool) -> laravel::Result<Vec<Value>> {
    let mut configs = if brief {
        HashMap::new()
    } else {
        configs_of(
            &providers
                .iter()
                .map(|provider| provider.internal_id.clone())
                .collect::<Vec<_>>(),
        )
        .await?
    };

    Ok(providers
        .iter()
        .map(|provider| {
            let mut out = Map::new();

            out.insert("alias".to_string(), json!(provider.provider_alias));
            if let Some(name) = provider.provider_display_name.as_ref().filter(|name| !name.is_empty()) {
                out.insert("displayName".to_string(), json!(name));
            }
            out.insert("internalId".to_string(), json!(provider.internal_id));
            out.insert("providerId".to_string(), json!(provider.provider_id));
            out.insert("enabled".to_string(), json!(provider.enabled));
            out.insert("trustEmail".to_string(), json!(provider.trust_email));
            out.insert("storeToken".to_string(), json!(provider.store_token));
            out.insert("addReadTokenRoleOnCreate".to_string(), json!(provider.add_token_role));
            out.insert(
                "authenticateByDefault".to_string(),
                json!(provider.authenticate_by_default),
            );
            out.insert("linkOnly".to_string(), json!(provider.link_only));

            if !brief {
                let config = configs.remove(&provider.internal_id).unwrap_or_default();
                out.insert("config".to_string(), Value::Object(config));
            }

            Value::Object(out)
        })
        .collect())
}

/// Config of the given providers by internal id, secrets masked.
async fn configs_of(ids: &[String]) -> laravel::Result<HashMap<String, Map<String, Value>>> {
    #[derive(db::FromRow)]
    struct Config {
        identity_provider_id: String,
        name: String,
        value: Option<String>,
    }

    let mut configs: HashMap<String, Map<String, Value>> = HashMap::new();

    for chunk in ids.chunks(1000) {
        let rows: Vec<Config> = db::table("identity_provider_config")
            .filter(col("identity_provider_id").is_in(chunk))
            .order_by("name")
            .get()
            .await?;

        for row in rows {
            let value = row.value.unwrap_or_default();
            let shown = if is_secret(&row.name) { MASK.to_string() } else { value };

            configs
                .entry(row.identity_provider_id)
                .or_default()
                .insert(row.name, Value::String(shown));
        }
    }

    Ok(configs)
}
