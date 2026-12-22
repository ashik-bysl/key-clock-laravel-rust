use laravel::prelude::*;

use crate::actions::groups::lifecycle::create_group;
use crate::actions::groups::lookup::group_in_realm;
use crate::actions::groups::representation::{View, groups_json};
use crate::actions::groups::search::page;
use crate::actions::groups::tree::Tree;
use crate::actions::realms::lifecycle::realm_by_name;
use crate::http::admin_error::admin_error;
use crate::http::handlers::groups::{outcome_response, valid_body};

#[laravel::query]
pub struct ChildQuery {
    search: Option<String>,
    #[default]
    exact: bool,
    first: Option<i64>,
    max: Option<i64>,
    #[serde(rename = "briefRepresentation")]
    brief_representation: Option<bool>,
    #[serde(rename = "subGroupsCount")]
    sub_groups_count: Option<bool>,
}

pub async fn index(
    Params((realm_name, group_id)): Params<(String, String)>,
    Query(params): Query<ChildQuery>,
) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(group) = group_in_realm(&realm.id, &group_id).await? else {
        return Ok(admin_error(404, "Group not found."));
    };

    if params.search.as_deref().is_some_and(|search| search.contains('\0')) {
        return Ok(admin_error(400, "Filter values cannot contain NUL."));
    }

    let tree = Tree::load(&realm.id).await?;
    let (first, max) = page(params.first, params.max);
    let matches = |name: &str| match params.search.as_deref() {
        None => true,
        Some(search) if params.exact => name == search,
        Some(search) => name.to_lowercase().contains(&search.to_lowercase()),
    };
    let children: Vec<_> = tree
        .children(&group.id)
        .into_iter()
        .filter(|child| matches(child.name.as_deref().unwrap_or_default()))
        .skip(first)
        .take(max)
        .collect();
    let view = View {
        brief: params.brief_representation.unwrap_or(true),
        count: params.sub_groups_count.unwrap_or(true),
        nest: false,
    };

    Ok(Json(groups_json(&children, &tree, view).await?).into_response())
}

pub async fn store(
    Params((realm_name, group_id)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(group) = group_in_realm(&realm.id, &group_id).await? else {
        return Ok(admin_error(404, "Group not found."));
    };

    let body = match valid_body(&request) {
        Ok(body) => body,
        Err(response) => return Ok(response),
    };

    outcome_response(create_group(&realm, Some(&group), &body).await?, &realm_name)
}
