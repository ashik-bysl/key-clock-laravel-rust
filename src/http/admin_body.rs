use laravel::prelude::*;
use serde_json::Value;

/// The body exactly as sent. The default input middleware would trim passwords
/// and turn blank strings into null, which loses what the admin typed.
pub fn raw_json(request: &Request) -> Option<Value> {
    serde_json::from_slice(request.content()?).ok()
}
