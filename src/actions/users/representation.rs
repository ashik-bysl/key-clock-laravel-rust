use serde_json::{Map, Value, json};

use crate::models::{UserAttribute, UserEntity};

pub async fn user_json(user: &UserEntity, brief: bool) -> laravel::Result<Value> {
    let mut out = Map::new();
    out.insert("id".to_string(), json!(user.id));
    out.insert("username".to_string(), json!(user.username));
    out.insert("email".to_string(), json!(user.email));
    out.insert("firstName".to_string(), json!(user.first_name));
    out.insert("lastName".to_string(), json!(user.last_name));
    out.insert("enabled".to_string(), json!(user.enabled));
    out.insert("emailVerified".to_string(), json!(user.email_verified));

    if !brief {
        out.insert("createdTimestamp".to_string(), json!(user.created_timestamp));
        out.insert("notBefore".to_string(), json!(user.not_before));
        out.insert("attributes".to_string(), Value::Object(attributes_of(&user.id).await?));
    }

    out.retain(|_, value| !value.is_null());

    Ok(Value::Object(out))
}

pub async fn attributes_of(user_id: &str) -> laravel::Result<Map<String, Value>> {
    let rows = UserAttribute::query()
        .filter(UserAttribute::user_id.eq(user_id))
        .order_by(UserAttribute::name)
        .get()
        .await?;
    let mut attributes = Map::new();

    for row in rows {
        let Some(value) = row.value else { continue };

        attributes
            .entry(row.name)
            .or_insert_with(|| Value::Array(Vec::new()))
            .as_array_mut()
            .expect("created as an array")
            .push(Value::String(value));
    }

    Ok(attributes)
}

pub fn validate(body: &Value) -> Result<(), String> {
    let Some(body) = body.as_object() else {
        return Err("The body must be a JSON object.".to_string());
    };

    if let Some(value) = present(body, "username") {
        let name = value.as_str().map(normalize).filter(|name| valid_username(name));

        if name.is_none() {
            return Err("Invalid username.".to_string());
        }
    }

    if let Some(value) = present(body, "email") {
        let email = value
            .as_str()
            .map(normalize)
            .filter(|email| email.is_empty() || valid_email(email));

        if email.is_none() {
            return Err("Invalid email.".to_string());
        }
    }

    for key in ["firstName", "lastName"] {
        if let Some(value) = present(body, key) {
            let valid = value
                .as_str()
                .is_some_and(|text| text.chars().count() <= 255 && !text.contains('\0'));

            if !valid {
                return Err(format!("Invalid value for {key}."));
            }
        }
    }

    for key in ["enabled", "emailVerified"] {
        if present(body, key).is_some_and(|value| !value.is_boolean()) {
            return Err(format!("Invalid value for {key}."));
        }
    }

    if let Some(value) = present(body, "attributes") {
        validate_attributes(value)?;
    }

    if let Some(value) = present(body, "credentials") {
        validate_credentials(value)?;
    }

    Ok(())
}

pub fn present<'a>(body: &'a Map<String, Value>, key: &str) -> Option<&'a Value> {
    body.get(key).filter(|value| !value.is_null())
}

pub fn normalize(text: &str) -> String {
    text.trim().to_lowercase()
}

pub fn username_of(body: &Map<String, Value>) -> Option<String> {
    present(body, "username").and_then(Value::as_str).map(normalize)
}

pub fn email_of(body: &Map<String, Value>) -> Option<String> {
    present(body, "email")
        .and_then(Value::as_str)
        .map(normalize)
        .filter(|email| !email.is_empty())
}

pub fn clears_email(body: &Map<String, Value>) -> bool {
    present(body, "email")
        .and_then(Value::as_str)
        .is_some_and(email_of_blank)
}

fn email_of_blank(email: &str) -> bool {
    normalize(email).is_empty()
}

fn valid_username(name: &str) -> bool {
    !name.is_empty() && name.chars().count() <= 255 && !name.chars().any(char::is_control)
}

fn valid_email(email: &str) -> bool {
    let mut parts = email.split('@');

    email.chars().count() <= 255
        && !email.chars().any(char::is_control)
        && matches!((parts.next(), parts.next(), parts.next()), (Some(local), Some(domain), None) if !local.is_empty() && !domain.is_empty())
}

fn validate_attributes(value: &Value) -> Result<(), String> {
    let Some(entries) = value.as_object() else {
        return Err("Invalid value for attributes.".to_string());
    };

    for (name, value) in entries {
        let values: Vec<&Value> = match value {
            Value::Array(items) => items.iter().collect(),
            single => vec![single],
        };
        let valid = !name.is_empty()
            && name.chars().count() <= 255
            && !name.contains('\0')
            && values.iter().all(|value| {
                scalar_text(value).is_some_and(|text| text.chars().count() <= 255 && !text.contains('\0'))
            });

        if !valid {
            return Err(format!("Invalid value for attribute {name}."));
        }
    }

    Ok(())
}

fn validate_credentials(value: &Value) -> Result<(), String> {
    let Some(items) = value.as_array() else {
        return Err("Invalid value for credentials.".to_string());
    };

    for item in items {
        let valid = item.get("type").is_some_and(Value::is_string)
            && item
                .get("value")
                .and_then(Value::as_str)
                .is_some_and(|text| !text.is_empty() && !text.contains('\0'))
            && item
                .get("temporary")
                .is_none_or(|flag| flag.is_null() || flag.is_boolean());

        if !valid {
            return Err("Invalid credential.".to_string());
        }
    }

    Ok(())
}

pub fn scalar_text(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(flag) => Some(flag.to_string()),
        _ => None,
    }
}
