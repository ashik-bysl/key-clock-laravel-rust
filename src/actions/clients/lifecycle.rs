use laravel::db::{self, col, values};
use laravel::model::create;
use serde_json::{Map, Value};

use super::lookup::client_in_realm;
use super::representation::{client_id_of, present, scalar_text};
use crate::actions::authz::resource_server::{disable, enable, has_server};
use crate::actions::realms::lifecycle::{lock_realm, purge};
use crate::models::{Client, Realm};

const SECRET_LENGTH: usize = 32;
const SECRET_ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";

/// How an update ended before it left the transaction.
enum Step {
    Saved,
    Refused,
    Gone,
}

pub enum ClientOutcome {
    Saved(String),
    IdUsed,
    NeedsConfidential,
    Gone,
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
    let authorization = flag("authorizationServicesEnabled", false);

    if authorization && (public_client || bearer_only) {
        return Ok(ClientOutcome::NeedsConfidential);
    }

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

        if authorization {
            enable(&id).await?;
        }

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

pub async fn update_client(
    realm: &Realm,
    client: &Client,
    body: &Map<String, Value>,
) -> laravel::Result<ClientOutcome> {
    let new_client_id = client_id_of(body).filter(|id| Some(id.as_str()) != client.client_id.as_deref());

    if let Some(id) = &new_client_id
        && client_id_taken(&realm.id, id, Some(&client.id)).await?
    {
        return Ok(ClientOutcome::IdUsed);
    }

    let text = |key: &str| {
        present(body, key)
            .and_then(Value::as_str)
            .map(|text| Some(text.to_string()).filter(|text| !text.is_empty()))
    };
    let flag = |key: &str| present(body, key).and_then(Value::as_bool);
    let number = |key: &str| present(body, key).and_then(Value::as_i64).map(|n| n as i32);

    let saved = db::transaction(async |_| {
        let row = || db::table("client").filter(col("id").eq(client.id.as_str()));

        let authorization = flag("authorizationServicesEnabled");
        let removes_server = authorization == Some(false) && has_server(&client.id).await?;
        let makes_unconfidential = flag("publicClient") == Some(true) || flag("bearerOnly") == Some(true);

        if authorization == Some(true) || removes_server || makes_unconfidential {
            if !lock_realm(&realm.id).await? {
                return Ok(Step::Gone);
            }

            let Some(current) = client_in_realm(&realm.id, &client.id).await? else {
                return Ok(Step::Gone);
            };
            let unconfidential = flag("publicClient").unwrap_or(current.public_client)
                || flag("bearerOnly").unwrap_or(current.bearer_only);
            let enabled = match authorization {
                Some(enabled) => enabled,
                None => has_server(&client.id).await?,
            };

            if enabled && unconfidential {
                return Ok(Step::Refused);
            }
        }

        if let Some(id) = &new_client_id {
            row().update(values! { client_id: id.as_str() }).await?;
        }

        if let Some(value) = text("name") {
            row().update(values! { name: value }).await?;
        }

        if let Some(value) = text("description") {
            row().update(values! { description: value }).await?;
        }

        if let Some(value) = text("rootUrl") {
            row().update(values! { root_url: value }).await?;
        }

        if let Some(value) = text("baseUrl") {
            row().update(values! { base_url: value }).await?;
        }

        if let Some(value) = text("adminUrl") {
            row().update(values! { management_url: value }).await?;
        }

        if let Some(value) = text("protocol") {
            row().update(values! { protocol: value }).await?;
        }

        if let Some(value) = text("clientAuthenticatorType") {
            row().update(values! { client_authenticator_type: value }).await?;
        }

        if let Some(value) = number("notBefore") {
            row().update(values! { not_before: value }).await?;
        }

        if let Some(value) = number("nodeReRegistrationTimeout") {
            row().update(values! { node_rereg_timeout: value }).await?;
        }

        if let Some(value) = flag("enabled") {
            row().update(values! { enabled: value }).await?;
        }

        if let Some(value) = flag("alwaysDisplayInConsole") {
            row().update(values! { always_display_in_console: value }).await?;
        }

        if let Some(value) = flag("bearerOnly") {
            row().update(values! { bearer_only: value }).await?;
        }

        if let Some(value) = flag("consentRequired") {
            row().update(values! { consent_required: value }).await?;
        }

        if let Some(value) = flag("standardFlowEnabled") {
            row().update(values! { standard_flow_enabled: value }).await?;
        }

        if let Some(value) = flag("implicitFlowEnabled") {
            row().update(values! { implicit_flow_enabled: value }).await?;
        }

        if let Some(value) = flag("directAccessGrantsEnabled") {
            row().update(values! { direct_access_grants_enabled: value }).await?;
        }

        if let Some(value) = flag("serviceAccountsEnabled") {
            row().update(values! { service_accounts_enabled: value }).await?;
        }

        if let Some(value) = flag("publicClient") {
            row().update(values! { public_client: value }).await?;
        }

        if let Some(value) = flag("frontchannelLogout") {
            row().update(values! { frontchannel_logout: value }).await?;
        }

        if let Some(value) = flag("fullScopeAllowed") {
            row().update(values! { full_scope_allowed: value }).await?;
        }

        if let Some(value) = flag("surrogateAuthRequired") {
            row().update(values! { surrogate_auth_required: value }).await?;
        }

        let public_client = flag("publicClient").unwrap_or(client.public_client);
        let bearer_only = flag("bearerOnly").unwrap_or(client.bearer_only);

        if public_client || bearer_only {
            if client.secret.is_some() {
                row().update(values! { secret: None::<String> }).await?;
            }
        } else if client.secret.is_none() {
            row().update(values! { secret: generate_secret() }).await?;
        }

        write_collections(&client.id, body).await?;

        match authorization {
            Some(true) => enable(&client.id).await?,
            Some(false) => disable(&client.id).await?,
            None => {}
        }

        Ok(Step::Saved)
    })
    .await;

    match saved {
        Ok(Step::Saved) => Ok(ClientOutcome::Saved(client.id.clone())),
        Ok(Step::Refused) => Ok(ClientOutcome::NeedsConfidential),
        Ok(Step::Gone) => Ok(ClientOutcome::Gone),
        Err(error)
            if db::is_unique_violation(&error)
                && match &new_client_id {
                    Some(id) => client_id_taken(&realm.id, id, Some(&client.id)).await?,
                    None => false,
                } =>
        {
            Ok(ClientOutcome::IdUsed)
        }
        Err(error) => Err(error),
    }
}

/// Under the realm lock, so role and group writes of the realm cannot slip a row in while the client goes.
pub async fn delete_client(realm_id: &str, client_uuid: &str) -> laravel::Result<()> {
    db::transaction(async |_| {
        lock_realm(realm_id).await?;

        purge("client", "id", client_uuid).await
    })
    .await
}
