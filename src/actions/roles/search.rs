use laravel::db::{self, col};

use crate::actions::groups::search::page;
use crate::models::KeycloakRole;

/// Roles of the realm (`client` is `None`) or of one client, ordered by name.
pub async fn find(
    realm_id: &str,
    client: Option<&str>,
    search: Option<&str>,
    first: Option<i64>,
    max: Option<i64>,
) -> laravel::Result<Result<Vec<KeycloakRole>, String>> {
    if search.is_some_and(|search| search.contains('\0')) {
        return Ok(Err("Filter values cannot contain NUL.".to_string()));
    }

    let mut query = db::table("keycloak_role");

    query = match client {
        Some(client) => query
            .filter(col("client_role").eq(true))
            .filter(col("client").eq(client)),
        None => query
            .filter(col("client_role").eq(false))
            .filter(col("realm_id").eq(realm_id)),
    };

    if let Some(search) = search {
        query = query.filter(col("name").contains(search));
    }

    let (first, max) = page(first, max);

    let roles = query
        .order_by("name")
        .order_by("id")
        .limit(max as u64)
        .offset(first as u64)
        .get::<KeycloakRole>()
        .await?;

    Ok(Ok(roles))
}
