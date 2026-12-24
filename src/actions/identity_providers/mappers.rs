use std::collections::HashMap;

use laravel::db::{self, col, values};
use serde_json::{Map, Value, json};

use super::representation::{config_entries, provider_in_realm};
use crate::actions::realms::lifecycle::lock_realm;
use crate::models::IdentityProviderMapper;

const LONGEST: usize = 255;

const COMMON_TYPES: [(&str, &str, &str); 3] = [
    (
        "hardcoded-attribute-idp-mapper",
        "Hardcoded Attribute",
        "Sets a user attribute to a fixed value.",
    ),
    (
        "oidc-hardcoded-role-idp-mapper",
        "Hardcoded Role",
        "Grants a fixed role to imported users.",
    ),
    (
        "hardcoded-user-session-attribute-idp-mapper",
        "Hardcoded User Session Attribute",
        "Sets a user session attribute to a fixed value.",
    ),
];

const OIDC_TYPES: [(&str, &str, &str); 3] = [
    (
        "oidc-role-idp-mapper",
        "Claim to Role",
        "Grants a role when a claim has a given value.",
    ),
    (
        "oidc-user-attribute-idp-mapper",
        "Attribute Importer",
        "Imports a claim into a user attribute.",
    ),
    (
        "oidc-username-idp-mapper",
        "Username Template Importer",
        "Builds the username from a template.",
    ),
];

const SAML_TYPES: [(&str, &str, &str); 3] = [
    (
        "saml-role-idp-mapper",
        "SAML Attribute to Role",
        "Grants a role when an attribute has a given value.",
    ),
    (
        "saml-user-attribute-idp-mapper",
        "Attribute Importer",
        "Imports a SAML attribute into a user attribute.",
    ),
    (
        "saml-username-idp-mapper",
        "Username Template Importer",
        "Builds the username from a template.",
    ),
];

pub enum MapperOutcome {
    Saved(String),
    NameUsed,
    NotFound,
}

pub struct MapperInput {
    pub name: String,
    pub mapper_type: String,
    pub config: Vec<(String, String)>,
}

fn types_of(provider_type: &str) -> impl Iterator<Item = &'static (&'static str, &'static str, &'static str)> {
    let own = if provider_type == "saml" {
        SAML_TYPES.iter()
    } else {
        OIDC_TYPES.iter()
    };

    COMMON_TYPES.iter().chain(own)
}

/// The mapper types a provider of this type supports, by type id.
pub fn mapper_types(provider_type: &str) -> Value {
    let types: Map<String, Value> = types_of(provider_type)
        .map(|(id, name, help)| {
            (
                id.to_string(),
                json!({"id": id, "name": name, "category": "Attribute Importer", "helpText": help, "properties": []}),
            )
        })
        .collect();

    Value::Object(types)
}

pub fn validate_mapper(body: &Value, provider_type: &str) -> Result<MapperInput, String> {
    let body = body.as_object().ok_or("The body must be a JSON object.")?;

    let name = body
        .get("name")
        .and_then(Value::as_str)
        .filter(|name| (1..=LONGEST).contains(&name.chars().count()) && !name.contains('\0'))
        .ok_or("The name is required.")?
        .to_string();

    let mapper_type = body
        .get("identityProviderMapper")
        .and_then(Value::as_str)
        .ok_or("The mapper type is required.")?
        .to_string();

    if !types_of(provider_type).any(|(id, _, _)| *id == mapper_type) {
        return Err("Unknown identity provider mapper type.".to_string());
    }

    Ok(MapperInput {
        name,
        mapper_type,
        config: config_entries(body.get("config"))?,
    })
}

pub async fn mapper_in_provider(
    realm_id: &str,
    alias: &str,
    mapper_id: &str,
) -> laravel::Result<Option<IdentityProviderMapper>> {
    if mapper_id.contains('\0') || alias.contains('\0') {
        return Ok(None);
    }

    IdentityProviderMapper::query()
        .filter(IdentityProviderMapper::realm_id.eq(realm_id))
        .filter(IdentityProviderMapper::idp_alias.eq(alias))
        .filter(IdentityProviderMapper::id.eq(mapper_id))
        .first()
        .await
}

pub async fn mappers_of(realm_id: &str, alias: &str) -> laravel::Result<Vec<IdentityProviderMapper>> {
    IdentityProviderMapper::query()
        .filter(IdentityProviderMapper::realm_id.eq(realm_id))
        .filter(IdentityProviderMapper::idp_alias.eq(alias))
        .order_by("name")
        .order_by("id")
        .get()
        .await
}

pub async fn mapper_json(mapper: &IdentityProviderMapper) -> laravel::Result<Value> {
    mappers_json(std::slice::from_ref(mapper))
        .await
        .map(|mut mappers| mappers.remove(0))
}

/// Renders mappers in the given order, with one query for all their configs.
pub async fn mappers_json(mappers: &[IdentityProviderMapper]) -> laravel::Result<Vec<Value>> {
    #[derive(db::FromRow)]
    struct Config {
        idp_mapper_id: String,
        name: String,
        value: Option<String>,
    }

    let ids: Vec<String> = mappers.iter().map(|mapper| mapper.id.clone()).collect();
    let mut configs: HashMap<String, Map<String, Value>> = HashMap::new();

    for chunk in ids.chunks(1000) {
        let rows: Vec<Config> = db::table("idp_mapper_config")
            .filter(col("idp_mapper_id").is_in(chunk))
            .order_by("name")
            .get()
            .await?;

        for row in rows {
            configs
                .entry(row.idp_mapper_id)
                .or_default()
                .insert(row.name, Value::String(row.value.unwrap_or_default()));
        }
    }

    Ok(mappers
        .iter()
        .map(|mapper| {
            json!({
                "id": mapper.id,
                "name": mapper.name,
                "identityProviderAlias": mapper.idp_alias,
                "identityProviderMapper": mapper.idp_mapper_name,
                "config": Value::Object(configs.remove(&mapper.id).unwrap_or_default()),
            })
        })
        .collect())
}

pub async fn create_mapper(realm_id: &str, alias: &str, input: &MapperInput) -> laravel::Result<MapperOutcome> {
    db::transaction(async |_| {
        if !lock_realm(realm_id).await? || provider_in_realm(realm_id, alias).await?.is_none() {
            return Ok(MapperOutcome::NotFound);
        }

        if name_taken(realm_id, alias, &input.name, None).await? {
            return Ok(MapperOutcome::NameUsed);
        }

        let id = uuid::Uuid::new_v4().to_string();

        db::table("identity_provider_mapper")
            .insert(values! {
                id: id.as_str(),
                name: input.name.as_str(),
                idp_alias: alias,
                idp_mapper_name: input.mapper_type.as_str(),
                realm_id: realm_id
            })
            .await?;
        insert_config(&id, input).await?;

        Ok(MapperOutcome::Saved(id))
    })
    .await
}

/// Replaces the name, the type and the whole config.
pub async fn update_mapper(
    realm_id: &str,
    alias: &str,
    mapper_id: &str,
    input: &MapperInput,
) -> laravel::Result<MapperOutcome> {
    db::transaction(async |_| {
        if !lock_realm(realm_id).await? || mapper_in_provider(realm_id, alias, mapper_id).await?.is_none() {
            return Ok(MapperOutcome::NotFound);
        }

        if name_taken(realm_id, alias, &input.name, Some(mapper_id)).await? {
            return Ok(MapperOutcome::NameUsed);
        }

        db::table("identity_provider_mapper")
            .filter(col("id").eq(mapper_id))
            .update(values! { name: input.name.as_str(), idp_mapper_name: input.mapper_type.as_str() })
            .await?;
        db::table("idp_mapper_config")
            .filter(col("idp_mapper_id").eq(mapper_id))
            .delete()
            .await?;
        insert_config(mapper_id, input).await?;

        Ok(MapperOutcome::Saved(mapper_id.to_string()))
    })
    .await
}

pub async fn delete_mapper(realm_id: &str, alias: &str, mapper_id: &str) -> laravel::Result<bool> {
    db::transaction(async |_| {
        if !lock_realm(realm_id).await? || mapper_in_provider(realm_id, alias, mapper_id).await?.is_none() {
            return Ok(false);
        }

        db::table("idp_mapper_config")
            .filter(col("idp_mapper_id").eq(mapper_id))
            .delete()
            .await?;
        db::table("identity_provider_mapper")
            .filter(col("id").eq(mapper_id))
            .delete()
            .await?;

        Ok(true)
    })
    .await
}

async fn name_taken(realm_id: &str, alias: &str, name: &str, except: Option<&str>) -> laravel::Result<bool> {
    let ids: Vec<String> = db::table("identity_provider_mapper")
        .filter(col("realm_id").eq(realm_id))
        .filter(col("idp_alias").eq(alias))
        .filter(col("name").eq(name))
        .pluck("id")
        .await?;

    Ok(ids.iter().any(|id| Some(id.as_str()) != except))
}

async fn insert_config(mapper_id: &str, input: &MapperInput) -> laravel::Result<()> {
    for (name, value) in &input.config {
        db::table("idp_mapper_config")
            .insert(values! { idp_mapper_id: mapper_id, name: name.as_str(), value: value.as_str() })
            .await?;
    }

    Ok(())
}
