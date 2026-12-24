use laravel::http::NoContent;
use laravel::prelude::*;
use serde_json::Value;

use crate::actions::role_mappings::direct::MappingOutcome;
use crate::http::admin_body::raw_json;
use crate::http::admin_error::admin_error;

#[laravel::query]
pub struct BriefQuery {
    #[serde(rename = "briefRepresentation")]
    pub brief_representation: Option<bool>,
}

impl BriefQuery {
    pub fn full(&self) -> bool {
        self.brief_representation == Some(false)
    }
}

/// `None` when the request carries no content at all, which means "every mapping".
pub fn delete_body(request: &Request) -> Result<Option<Value>, Response> {
    let invalid = || admin_error(400, "The body must be a JSON array of roles.");

    match request.content() {
        Some(bytes) if !bytes.is_empty() => raw_json(request).map(Some).ok_or_else(invalid),
        Some(_) => Ok(None),
        // A multipart body is also `None`; it must not read as "no body".
        None if request
            .header("content-type")
            .is_some_and(|kind| kind.starts_with("multipart/")) =>
        {
            Err(invalid())
        }
        None => Ok(None),
    }
}

pub fn outcome_response(outcome: MappingOutcome) -> Response {
    match outcome {
        MappingOutcome::Done => NoContent.into_response(),
        MappingOutcome::NotFound(message) => admin_error(404, message),
        MappingOutcome::Invalid(message) => admin_error(400, &message),
    }
}
