use laravel::db::{self, col, values};
use laravel::model::create;
use serde_json::{Map, Value};

use super::representation::{email_of, present, scalar_text, username_of};
use crate::actions::auth::password::set_password;
use crate::models::{Realm, UserEntity};

pub enum UserOutcome {
    Saved(String),
    NameUsed,
    EmailUsed,
}

pub async fn create_user(realm: &Realm, body: &Map<String, Value>) -> laravel::Result<UserOutcome> {
    let username = username_of(body).expect("validated and required");
    let email = email_of(body);

    if let Some(taken) = taken(realm, None, &username, email.as_deref()).await? {
        return Ok(taken);
    }

    let saved = db::transaction(async |_| {
        let id = uuid::Uuid::new_v4().to_string();
        let keep_email = email.is_some() && !realm.duplicate_emails_allowed;

        create!(UserEntity {
            id: id.clone(),
            username: username.clone(),
            email: email.clone(),
            email_constraint: if keep_email {
                email.clone().unwrap_or_default()
            } else {
                uuid::Uuid::new_v4().to_string()
            },
            first_name: present(body, "firstName").and_then(Value::as_str).map(str::to_string),
            last_name: present(body, "lastName").and_then(Value::as_str).map(str::to_string),
            realm_id: realm.id.clone(),
            enabled: present(body, "enabled").and_then(Value::as_bool).unwrap_or(false),
            email_verified: present(body, "emailVerified").and_then(Value::as_bool).unwrap_or(false),
            created_timestamp: jsonwebtoken::get_current_timestamp() as i64 * 1000
        })
        .await?;

        if let Some(Value::Object(attributes)) = present(body, "attributes") {
            replace_attributes(&id, attributes).await?;
        }

        for credential in present(body, "credentials")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            if credential["type"] == "password" {
                let temporary = credential["temporary"].as_bool().unwrap_or(false);

                set_password(&id, credential["value"].as_str().expect("validated")).await?;
                require_password_change(&id, temporary).await?;
            }
        }

        Ok(id)
    })
    .await;

    match saved {
        Ok(id) => Ok(UserOutcome::Saved(id)),
        Err(error) if db::is_unique_violation(&error) => {
            taken(realm, None, &username, email.as_deref()).await?.ok_or(error)
        }
        Err(error) => Err(error),
    }
}

/// Finds a user of the realm that already holds the username or, when emails must be unique, the email.
pub async fn taken(
    realm: &Realm,
    own_id: Option<&str>,
    username: &str,
    email: Option<&str>,
) -> laravel::Result<Option<UserOutcome>> {
    let others = |query: db::Builder| match own_id {
        Some(id) => query.filter(col("id").ne(id)),
        None => query,
    };

    let same_name = others(
        db::table("user_entity")
            .filter(col("realm_id").eq(realm.id.as_str()))
            .filter(col("username").eq(username)),
    );

    if same_name.exists().await? {
        return Ok(Some(UserOutcome::NameUsed));
    }

    if let Some(email) = email.filter(|_| !realm.duplicate_emails_allowed) {
        let same_email = others(
            db::table("user_entity")
                .filter(col("realm_id").eq(realm.id.as_str()))
                .filter(col("email").eq(email)),
        );

        if same_email.exists().await? {
            return Ok(Some(UserOutcome::EmailUsed));
        }
    }

    Ok(None)
}

pub async fn replace_attributes(user_id: &str, attributes: &Map<String, Value>) -> laravel::Result<()> {
    db::table("user_attribute")
        .filter(col("user_id").eq(user_id))
        .delete()
        .await?;

    for (name, value) in attributes {
        let items: Vec<&Value> = match value {
            Value::Array(items) => items.iter().collect(),
            single => vec![single],
        };

        for text in items.into_iter().filter_map(scalar_text) {
            db::table("user_attribute")
                .insert(values! { id: uuid::Uuid::new_v4().to_string(), user_id: user_id, name: name.as_str(), value: text })
                .await?;
        }
    }

    Ok(())
}

/// A temporary password forces a change at next login; a permanent one lifts that.
pub async fn require_password_change(user_id: &str, temporary: bool) -> laravel::Result<()> {
    db::table("user_required_action")
        .filter(col("user_id").eq(user_id))
        .filter(col("required_action").eq("UPDATE_PASSWORD"))
        .delete()
        .await?;

    if temporary {
        db::table("user_required_action")
            .insert(values! { user_id: user_id, required_action: "UPDATE_PASSWORD" })
            .await?;
    }

    Ok(())
}
