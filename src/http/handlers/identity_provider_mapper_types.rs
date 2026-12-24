use laravel::prelude::*;

use crate::actions::identity_providers::mappers::mapper_types;
use crate::actions::identity_providers::representation::provider_in_realm;
use crate::actions::realms::lifecycle::realm_by_name;
use crate::http::admin_error::admin_error;

pub async fn index(Params((realm_name, alias)): Params<(String, String)>) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(provider) = provider_in_realm(&realm.id, &alias).await? else {
        return Ok(admin_error(404, "Identity provider not found."));
    };

    Ok(Json(mapper_types(provider.provider_id.as_deref().unwrap_or_default())).into_response())
}
