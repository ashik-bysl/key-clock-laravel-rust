use laravel::prelude::*;
use serde_json::json;

pub fn admin_error(status: u16, message: &str) -> Response {
    Json(json!({ "errorMessage": message }))
        .with_status(status)
        .into_response()
}
