use laravel::http::NoContent;
use laravel::prelude::*;
use serde_json::Value;

use crate::actions::auth::password_policy;
use crate::actions::realms::lifecycle::realm_by_name;
use crate::actions::users::lifecycle::reset_password;
use crate::actions::users::lookup::user_in_realm;
use crate::http::admin_body::raw_json;
use crate::http::admin_error::admin_error;

const LONGEST_PASSWORD: usize = 1000;

pub async fn update(
    Params((realm_name, user_id)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(user) = user_in_realm(&realm.id, &user_id).await? else {
        return Ok(admin_error(404, "User not found."));
    };

    let Ok(body) = raw_json(&request).ok_or(()) else {
        return Ok(admin_error(400, "The body must be valid JSON."));
    };

    let Some(password) = body
        .get("value")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty() && value.chars().count() <= LONGEST_PASSWORD && !value.contains('\0'))
    else {
        return Ok(admin_error(400, "Invalid password."));
    };

    if body.get("type").and_then(Value::as_str) != Some("password") {
        return Ok(admin_error(400, "Only password credentials can be reset."));
    }

    let temporary = match body.get("temporary") {
        None | Some(Value::Null) => false,
        Some(Value::Bool(flag)) => *flag,
        Some(_) => return Ok(admin_error(400, "Invalid value for temporary.")),
    };

    if let Err(message) = password_policy::check(
        realm.password_policy.as_deref(),
        user.username.as_deref().unwrap_or_default(),
        password,
    ) {
        return Ok(admin_error(400, &message));
    }

    reset_password(&user.id, password, temporary).await?;

    Ok(NoContent.into_response())
}
