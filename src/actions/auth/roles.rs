use crate::models::{KeycloakRole, UserEntity, UserRoleMapping};

pub async fn realm_role_names(user_id: &str) -> laravel::Result<Vec<String>> {
    let Some(realm_id) = UserEntity::first_where(UserEntity::id.eq(user_id))
        .await?
        .and_then(|user| user.realm_id)
    else {
        return Ok(Vec::new());
    };

    let mappings = UserRoleMapping::query()
        .filter(UserRoleMapping::user_id.eq(user_id))
        .get()
        .await?;

    let mut names = Vec::new();

    for mapping in mappings {
        let role = KeycloakRole::first_where(KeycloakRole::id.eq(mapping.role_id.as_str())).await?;

        if let Some(role) = role.filter(|role| !role.client_role && role.realm_id.as_deref() == Some(realm_id.as_str()))
        {
            names.extend(role.name);
        }
    }

    names.sort();

    Ok(names)
}
