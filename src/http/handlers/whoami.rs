use laravel::auth::Authenticated;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::guards::AdminPrincipal;

pub async fn show(Authenticated(admin): Authenticated<AdminPrincipal>) -> Json<Value> {
    Json(json!({ "sub": admin.user_id, "preferred_username": admin.username, "roles": admin.roles }))
}
