use laravel::prelude::*;

use crate::actions::groups::lookup::group_in_realm;
use crate::actions::groups::representation::{View, group_json, groups_json};
use crate::actions::groups::search::{self, GroupFilter};
use crate::actions::groups::tree::{TOP_LEVEL, Tree};
use crate::actions::realms::lifecycle::realm_by_name;
use crate::http::admin_error::admin_error;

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
