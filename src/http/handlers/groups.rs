use laravel::http::NoContent;
use laravel::prelude::*;
use serde_json::{Map, Value};

use crate::actions::groups::lifecycle::{GroupOutcome, create_group, delete_group, update_group};
use crate::actions::groups::lookup::group_in_realm;
use crate::actions::groups::representation::{View, group_json, groups_json, name_of, validate};
use crate::actions::groups::search::{self, GroupFilter};
use crate::actions::groups::tree::{TOP_LEVEL, Tree};
use crate::actions::realms::lifecycle::realm_by_name;
use crate::http::admin_body::raw_json;
use crate::http::admin_error::admin_error;
use crate::http::handlers::realms::escape_segment;

pub async fn show(Params((realm_name, group_id)): Params<(String, String)>) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(group) = group_in_realm(&realm.id, &group_id).await? else {
        return Ok(admin_error(404, "Group not found."));
    };

    let tree = Tree::load(&realm.id).await?;

    Ok(Json(group_json(&group, &tree).await?).into_response())
}

#[laravel::query]
pub struct GroupQuery {
    search: Option<String>,
    #[default]
    exact: bool,
    q: Option<String>,
    first: Option<i64>,
    max: Option<i64>,
    #[serde(rename = "briefRepresentation")]
    brief_representation: Option<bool>,
    #[serde(rename = "populateHierarchy")]
    populate_hierarchy: Option<bool>,
    #[serde(rename = "subGroupsCount")]
    sub_groups_count: Option<bool>,
}

pub async fn index(Params(realm_name): Params<String>, Query(params): Query<GroupQuery>) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let filter = GroupFilter {
        search: params.search,
        exact: params.exact,
        q: params.q,
    };
    let tree = Tree::load(&realm.id).await?;
    let mut view = View {
        brief: params.brief_representation.unwrap_or(true),
        count: params.sub_groups_count.unwrap_or(true),
        nest: params.populate_hierarchy.unwrap_or(true),
    };

    let groups: Vec<_> = if filter.is_empty() {
        let (first, max) = search::page(params.first, params.max);

        tree.children(TOP_LEVEL)
            .into_iter()
            .skip(first)
            .take(max)
            .cloned()
            .collect()
    } else {
        view.nest = false;

        match search::find(&realm.id, &filter, params.first, params.max).await? {
            Ok(groups) => groups,
            Err(message) => return Ok(admin_error(400, &message)),
        }
    };
    let refs: Vec<_> = groups.iter().collect();

    Ok(Json(groups_json(&refs, &tree, view).await?).into_response())
}

#[laravel::query]
pub struct CountQuery {
    #[default]
    top: bool,
    search: Option<String>,
}

pub async fn count(Params(realm_name): Params<String>, Query(params): Query<CountQuery>) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    match search::count(&realm.id, params.top, params.search.as_deref()).await? {
        Ok(total) => Ok(Json(serde_json::json!({ "count": total })).into_response()),
        Err(message) => Ok(admin_error(400, &message)),
    }
}

pub async fn store(Params(realm_name): Params<String>, request: Request) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let body = match valid_body(&request) {
        Ok(body) => body,
        Err(response) => return Ok(response),
    };

    outcome_response(create_group(&realm, None, &body).await?, &realm_name)
}

/// The JSON object of a create request, or the 400 to send back. A body without `id` must carry a `name`.
pub fn valid_body(request: &Request) -> Result<Map<String, Value>, Response> {
    let Some(body) = raw_json(request) else {
        return Err(admin_error(400, "The body must be valid JSON."));
    };

    if let Err(message) = validate(&body) {
        return Err(admin_error(400, &message));
    }

    let body = body.as_object().expect("validated as an object").clone();
    let names_existing = body.get("id").is_some_and(|id| !id.is_null());

    if !names_existing && name_of(&body).is_none() {
        return Err(admin_error(400, "The name is required."));
    }

    Ok(body)
}

pub fn outcome_response(outcome: GroupOutcome, realm_name: &str) -> laravel::Result<Response> {
    Ok(match outcome {
        GroupOutcome::Created(id) => created_response(realm_name, &id),
        GroupOutcome::Saved => NoContent.into_response(),
        GroupOutcome::NameUsed => admin_error(409, "Sibling group exists with same name."),
        GroupOutcome::NotFound => admin_error(404, "Group not found."),
        GroupOutcome::TooDeep => admin_error(400, "Groups can be nested at most 100 levels deep."),
        GroupOutcome::Cycle => admin_error(400, "A group cannot be moved into itself or its descendants."),
    })
}

pub fn created_response(realm_name: &str, id: &str) -> Response {
    String::new().with_status(201).into_response().with_header(
        "Location",
        format!(
            "{}/admin/realms/{}/groups/{id}",
            laravel::config().app.url,
            escape_segment(realm_name)
        ),
    )
}

pub async fn update(
    Params((realm_name, group_id)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(group) = group_in_realm(&realm.id, &group_id).await? else {
        return Ok(admin_error(404, "Group not found."));
    };

    let Some(body) = raw_json(&request) else {
        return Ok(admin_error(400, "The body must be valid JSON."));
    };

    if let Err(message) = validate(&body) {
        return Ok(admin_error(400, &message));
    }

    outcome_response(
        update_group(&realm.id, &group.id, body.as_object().expect("validated as an object")).await?,
        &realm_name,
    )
}

pub async fn destroy(Params((realm_name, group_id)): Params<(String, String)>) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(group) = group_in_realm(&realm.id, &group_id).await? else {
        return Ok(admin_error(404, "Group not found."));
    };

    if !delete_group(&realm.id, &group.id).await? {
        return Ok(admin_error(404, "Group not found."));
    }

    Ok(NoContent.into_response())
}
