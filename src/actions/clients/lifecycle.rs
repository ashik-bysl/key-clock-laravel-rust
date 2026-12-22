use laravel::db::{self, col, values};
use laravel::model::create;
use serde_json::{Map, Value};

use super::representation::{client_id_of, present, scalar_text};
use crate::models::{Client, Realm};

const SECRET_LENGTH: usize = 32;
const SECRET_ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";

pub enum ClientOutcome {
    Saved(String),
    IdUsed,
}

pub async fn create_client(realm: &Realm, body: &Map<String, Value>) -> laravel::Result<ClientOutcome> {
    let client_id = client_id_of(body).expect("validated and required");

    if client_id_taken(&realm.id, &client_id, None).await? {
        return Ok(ClientOutcome::IdUsed);
    }

    let text = |key: &str| {
        present(body, key)
            .and_then(Value::as_str)
            .filter(|text| !text.is_empty())
            .map(str::to_string)
    };
    let flag = |key: &str, default: bool| present(body, key).and_then(Value::as_bool).unwrap_or(default);
    let number = |key: &str| present(body, key).and_then(Value::as_i64).map(|n| n as i32);
    let public_client = flag("publicClient", false);
    let bearer_only = flag("bearerOnly", false);
    let secret = if public_client || bearer_only {
        None
    } else {
        Some(text("secret").unwrap_or_else(generate_secret))
    };

    let saved = db::transaction(async |_| {
        let id = uuid::Uuid::new_v4().to_string();

        create!(Client {
            id: id.clone(),
            client_id: client_id.clone(),
            realm_id: realm.id.clone(),
            name: text("name"),
            description: text("description"),
            root_url: text("rootUrl"),
            base_url: text("baseUrl"),
            management_url: text("adminUrl"),
            protocol: text("protocol").unwrap_or_else(|| "openid-connect".to_string()),
            client_authenticator_type: text("clientAuthenticatorType").unwrap_or_else(|| "client-secret".to_string()),
            secret: secret.clone(),
            not_before: number("notBefore"),
            node_rereg_timeout: number("nodeReRegistrationTimeout"),
            enabled: flag("enabled", true),
            always_display_in_console: flag("alwaysDisplayInConsole", false),
            bearer_only: bearer_only,
            consent_required: flag("consentRequired", false),
            standard_flow_enabled: flag("standardFlowEnabled", true),
            implicit_flow_enabled: flag("implicitFlowEnabled", false),
            direct_access_grants_enabled: flag("directAccessGrantsEnabled", false),
            service_accounts_enabled: flag("serviceAccountsEnabled", false),
            public_client: public_client,
            frontchannel_logout: flag("frontchannelLogout", false),
            full_scope_allowed: flag("fullScopeAllowed", true),
            surrogate_auth_required: flag("surrogateAuthRequired", false)
        })
        .await?;

        write_collections(&id, body).await?;

        Ok(id)
    })
    .await;

    match saved {
        Ok(id) => Ok(ClientOutcome::Saved(id)),
        Err(error) if db::is_unique_violation(&error) && client_id_taken(&realm.id, &client_id, None).await? => {
            Ok(ClientOutcome::IdUsed)
        }
        Err(error) => Err(error),
    }
}

pub async fn client_id_taken(realm_id: &str, client_id: &str, own_id: Option<&str>) -> laravel::Result<bool> {
    let mut query = db::table("client")
        .filter(col("realm_id").eq(realm_id))
        .filter(col("client_id").eq(client_id));

    if let Some(id) = own_id {
        query = query.filter(col("id").ne(id));
    }

    query.exists().await
}

/// Replaces redirect URIs, web origins and attributes for the keys the body carries.
pub async fn write_collections(client_id: &str, body: &Map<String, Value>) -> laravel::Result<()> {
    for (key, table) in [("redirectUris", "redirect_uris"), ("webOrigins", "web_origins")] {
        let Some(Value::Array(items)) = present(body, key) else {
            continue;
        };

        db::table(table).filter(col("client_id").eq(client_id)).delete().await?;

        let mut seen = Vec::new();

        for item in items.iter().filter_map(Value::as_str) {
            if !seen.contains(&item) {
                seen.push(item);
                db::table(table)
                    .insert(values! { client_id: client_id, value: item })
                    .await?;
            }
        }
    }

    if let Some(Value::Object(attributes)) = present(body, "attributes") {
        db::table("client_attributes")
            .filter(col("client_id").eq(client_id))
            .delete()
            .await?;

        for (name, value) in attributes {
            let text = scalar_text(value).expect("validated");

            db::table("client_attributes")
                .insert(values! { client_id: client_id, name: name.as_str(), value: text })
                .await?;
        }
    }

    Ok(())
}

fn generate_secret() -> String {
    (0..SECRET_LENGTH)
        .map(|_| SECRET_ALPHABET[rand::random::<u32>() as usize % SECRET_ALPHABET.len()] as char)
        .collect()
}
