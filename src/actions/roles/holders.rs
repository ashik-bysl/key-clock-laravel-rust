use laravel::db::{self, col};

use crate::actions::groups::search::page;
use crate::models::{KeycloakGroup, UserEntity};

/// Users of the realm that have the role mapped directly, ordered by username.
pub async fn users(
    realm_id: &str,
    role_id: &str,
    first: Option<i64>,
    max: Option<i64>,
) -> laravel::Result<Vec<UserEntity>> {
    let (first, max) = page(first, max);

    db::table("user_entity")
        .filter(col("realm_id").eq(realm_id))
        .filter(db::exists(
            db::table("user_role_mapping")
                .filter(col("user_role_mapping.user_id").eq(col("user_entity.id")))
                .filter(col("role_id").eq(role_id)),
        ))
        .order_by("username")
        .order_by("id")
        .limit(max as u64)
        .offset(first as u64)
        .get::<UserEntity>()
        .await
}

/// Groups of the realm that have the role mapped directly, ordered by name.
pub async fn groups(
    realm_id: &str,
    role_id: &str,
    first: Option<i64>,
    max: Option<i64>,
) -> laravel::Result<Vec<KeycloakGroup>> {
    let (first, max) = page(first, max);

    db::table("keycloak_group")
        .filter(col("realm_id").eq(realm_id))
        .filter(db::exists(
            db::table("group_role_mapping")
                .filter(col("group_role_mapping.group_id").eq(col("keycloak_group.id")))
                .filter(col("role_id").eq(role_id)),
        ))
        .order_by("name")
        .order_by("id")
        .limit(max as u64)
        .offset(first as u64)
        .get::<KeycloakGroup>()
        .await
}
