use laravel::prelude::*;

use crate::actions::groups::representation::{View, groups_json};
use crate::actions::groups::tree::Tree;
use crate::actions::realms::lifecycle::realm_by_name;
use crate::actions::roles::holders;
use crate::actions::roles::lookup::role_named;
use crate::actions::users::representation::user_json;
use crate::http::admin_error::admin_error;
use crate::models::{KeycloakRole, Realm};

#[laravel::query]
pub struct HolderQuery {
    first: Option<i64>,
    max: Option<i64>,
    #[serde(rename = "briefRepresentation")]
    brief_representation: Option<bool>,
}

pub async fn users(
    Params((realm_name, role_name)): Params<(String, String)>,
    Query(params): Query<HolderQuery>,
) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(role) = role_named(&realm.id, None, &role_name).await? else {
        return Ok(admin_error(404, "Role not found."));
    };

    users_with(&realm, &role, &params).await
}

pub async fn groups(
    Params((realm_name, role_name)): Params<(String, String)>,
    Query(params): Query<HolderQuery>,
) -> laravel::Result<Response> {
    let Some(realm) = realm_by_name(&realm_name).await? else {
        return Ok(admin_error(404, "Realm not found."));
    };

    let Some(role) = role_named(&realm.id, None, &role_name).await? else {
        return Ok(admin_error(404, "Role not found."));
    };

    groups_with(&realm, &role, &params).await
}

/// Full representations unless `briefRepresentation=true`.
pub async fn users_with(realm: &Realm, role: &KeycloakRole, params: &HolderQuery) -> laravel::Result<Response> {
    let brief = params.brief_representation == Some(true);
    let found = holders::users(&realm.id, &role.id, params.first, params.max).await?;
    let mut users = Vec::with_capacity(found.len());

    for user in &found {
        users.push(user_json(user, brief).await?);
    }

    Ok(Json(users).into_response())
}

/// Brief representations unless `briefRepresentation=false`.
pub async fn groups_with(realm: &Realm, role: &KeycloakRole, params: &HolderQuery) -> laravel::Result<Response> {
    let view = View {
        brief: params.brief_representation != Some(false),
        count: true,
        nest: false,
    };
    let found = holders::groups(&realm.id, &role.id, params.first, params.max).await?;
    let refs: Vec<_> = found.iter().collect();
    let tree = Tree::load(&realm.id).await?;

    Ok(Json(groups_json(&refs, &tree, view).await?).into_response())
}
