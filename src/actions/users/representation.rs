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
