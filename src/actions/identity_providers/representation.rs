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

const TYPES: &[&str] = &[
    "oidc",
    "keycloak-oidc",
    "saml",
    "github",
    "google",
    "facebook",
    "microsoft",
    "twitter",
    "gitlab",
    "bitbucket",
    "linkedin",
    "stackoverflow",
    "instagram",
    "paypal",
    "openshift-v3",
    "openshift-v4",
];

const MOST_CONFIG: usize = 200;
const LONGEST: usize = 255;

pub struct ProviderInput {
    pub alias: String,
    pub provider_id: String,
    pub display_name: Option<String>,
    pub enabled: bool,
    pub trust_email: bool,
    pub store_token: bool,
    pub add_token_role: bool,
    pub authenticate_by_default: bool,
    pub link_only: bool,
    pub config: Vec<(String, String)>,
}

/// Checks a provider body. `stored_type` is the type of the provider being updated, which cannot change.
pub fn validate_provider(body: &Value, stored_type: Option<&str>) -> Result<ProviderInput, String> {
    let body = body.as_object().ok_or("The body must be a JSON object.")?;

    let alias = body
        .get("alias")
        .and_then(Value::as_str)
        .filter(|alias| (1..=LONGEST).contains(&alias.chars().count()) && !alias.contains(['/', '\0']))
        .ok_or("The alias is required and cannot contain a slash.")?
        .to_string();

    let provider_id = body
        .get("providerId")
        .and_then(Value::as_str)
        .ok_or("The provider type is required.")?
        .to_string();

    if !TYPES.contains(&provider_id.as_str()) {
        return Err("Unknown identity provider type.".to_string());
    }

    if stored_type.is_some_and(|stored| stored != provider_id) {
        return Err("The provider type cannot be changed.".to_string());
    }

    let display_name = match body.get("displayName") {
        None | Some(Value::Null) => None,
        Some(Value::String(name)) if name.chars().count() <= LONGEST && !name.contains('\0') => {
            Some(name.clone()).filter(|name| !name.is_empty())
        }
        Some(_) => return Err("The display name must be text of at most 255 characters.".to_string()),
    };

    let flag = |key: &str, default: bool| match body.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(Value::Bool(value)) => Ok(*value),
        Some(_) => Err(format!("{key} must be true or false.")),
    };

    Ok(ProviderInput {
        alias,
        provider_id,
        display_name,
        enabled: flag("enabled", true)?,
        trust_email: flag("trustEmail", false)?,
        store_token: flag("storeToken", false)?,
        add_token_role: flag("addReadTokenRoleOnCreate", true)?,
        authenticate_by_default: flag("authenticateByDefault", false)?,
        link_only: flag("linkOnly", false)?,
        config: config_entries(body.get("config"))?,
    })
}

/// The config as text pairs; a number or boolean becomes text and a null value is left out.
pub fn config_entries(config: Option<&Value>) -> Result<Vec<(String, String)>, String> {
    let object = match config {
        None | Some(Value::Null) => return Ok(Vec::new()),
        Some(Value::Object(object)) => object,
        Some(_) => return Err("The config must be a JSON object.".to_string()),
    };

    if object.len() > MOST_CONFIG {
        return Err(format!("The config can have at most {MOST_CONFIG} entries."));
    }

    let mut entries = Vec::new();

    for (key, value) in object {
        if !(1..=LONGEST).contains(&key.chars().count()) || key.contains('\0') {
            return Err("A config key must be 1 to 255 characters without NUL.".to_string());
        }

        let text = match value {
            Value::Null => continue,
            Value::String(text) => text.clone(),
            Value::Number(number) => number.to_string(),
            Value::Bool(flag) => flag.to_string(),
            _ => return Err("A config value must be text, a number or true or false.".to_string()),
        };

        if text.contains('\0') {
            return Err("A config value cannot contain NUL.".to_string());
        }

        entries.push((key.clone(), text));
    }

    Ok(entries)
}
