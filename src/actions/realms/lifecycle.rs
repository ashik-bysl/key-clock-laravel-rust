use laravel::db::{self, col, values};
use laravel::model::create;
use serde_json::{Map, Value};

use super::representation::write;
use crate::actions::auth::keys::create_signing_key;
use crate::models::Realm;

pub enum SaveOutcome {
    Saved,
    NameUsed,
}

pub async fn realm_by_name(name: &str) -> laravel::Result<Option<Realm>> {
    Realm::first_where(Realm::name.eq(name)).await
}

pub async fn create_realm(name: &str, body: &Map<String, Value>) -> laravel::Result<SaveOutcome> {
    let created = db::transaction(async |_| {
        if realm_by_name(name).await?.is_some() {
            return Ok(false);
        }

        let realm = create!(Realm {
            id: uuid::Uuid::new_v4().to_string(),
            name: name
        })
        .await?;
        write(&realm.id, body).await?;
        create_signing_key(&realm.id).await?;

        Ok(true)
    })
    .await;

    match created {
        Ok(true) => Ok(SaveOutcome::Saved),
        Ok(false) => Ok(SaveOutcome::NameUsed),
        Err(error) if error.to_string().contains("realm_name_key") => Ok(SaveOutcome::NameUsed),
        Err(error) => Err(error),
    }
}

pub async fn update_realm(realm: &Realm, body: &Map<String, Value>) -> laravel::Result<SaveOutcome> {
    let new_name = body
        .get("realm")
        .and_then(Value::as_str)
        .filter(|name| Some(*name) != realm.name.as_deref());

    if let Some(name) = new_name
        && realm_by_name(name).await?.is_some()
    {
        return Ok(SaveOutcome::NameUsed);
    }

    let updated = db::transaction(async |_| {
        if let Some(name) = new_name {
            db::table("realm")
                .filter(col("id").eq(realm.id.as_str()))
                .update(values! { name: name })
                .await?;
        }

        write(&realm.id, body).await
    })
    .await;

    match updated {
        Ok(()) => Ok(SaveOutcome::Saved),
        Err(error) if error.to_string().contains("realm_name_key") => Ok(SaveOutcome::NameUsed),
        Err(error) => Err(error),
    }
}
