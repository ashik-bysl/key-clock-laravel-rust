use laravel::http::NoContent;
use laravel::prelude::*;

use crate::actions::protocol_mappers::lifecycle::{MapperOutcome, create_mappers};
use crate::actions::protocol_mappers::owner::{OwnerKind, client_owner};
use crate::actions::protocol_mappers::representation::{missing_field, validate};
use crate::actions::realms::lifecycle::realm_by_name;
use crate::http::admin_body::raw_json;
use crate::http::admin_error::admin_error;

const MOST_PER_REQUEST: usize = 100;

pub async fn store(
    Params((realm_name, client_id)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(owner) = client_owner(&realm.id, &client_id).await? else {
        return Ok(admin_error(404, OwnerKind::Client.missing()));
    };

    let Some(body) = raw_json(&request) else {
        return Ok(admin_error(400, "The body must be valid JSON."));
    };

    let Some(entries) = body.as_array().filter(|entries| entries.len() <= MOST_PER_REQUEST) else {
        return Ok(admin_error(
            400,
            "The body must be a list of at most 100 protocol mappers.",
        ));
    };

    let mut mappers = Vec::new();

    for entry in entries {
        if let Err(message) = validate(entry, &owner, None) {
            return Ok(admin_error(400, &message));
        }

        let mapper = entry.as_object().expect("validated as an object");

        if let Some(field) = missing_field(mapper) {
            return Ok(admin_error(400, &format!("The {field} is required.")));
        }

        mappers.push(mapper.clone());
    }

    match create_mappers(&realm.id, &owner, &mappers).await? {
        MapperOutcome::Saved(_) => Ok(NoContent.into_response()),
        MapperOutcome::NameUsed => Ok(admin_error(409, "Protocol mapper exists with same name.")),
        MapperOutcome::NotFound => Ok(admin_error(404, OwnerKind::Client.missing())),
    }
}
