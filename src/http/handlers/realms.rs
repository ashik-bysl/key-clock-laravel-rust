use laravel::prelude::*;
use serde_json::Value;

use crate::actions::realms::lifecycle::realm_by_name;
use crate::actions::realms::representation::realm_json;
use crate::http::admin_error::admin_error;
use crate::models::Realm;

#[laravel::query]
pub struct ListParams {
    #[serde(rename = "briefRepresentation")]
    #[default]
    brief_representation: bool,
}

pub async fn index(Query(params): Query<ListParams>) -> laravel::Result<Json<Vec<Value>>> {
    let realms = Realm::query().order_by(Realm::name).get().await?;
    let mut out = Vec::new();

    for realm in realms.iter().filter(|realm| realm.name.is_some()) {
        out.push(realm_json(realm, params.brief_representation).await?);
    }

    Ok(Json(out))
}

pub async fn show(Params(name): Params<String>) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    Ok(Json(realm_json(&realm, false).await?).into_response())
}
