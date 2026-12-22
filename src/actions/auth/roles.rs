use crate::models::{KeycloakRole, UserRoleMapping};

pub async fn realm_role_names(user_id: &str) -> laravel::Result<Vec<String>> {
    let mappings = UserRoleMapping::query()
        .filter(UserRoleMapping::user_id.eq(user_id))
        .get()
        .await?;

    let mut names = Vec::new();

    for mapping in mappings {
        let role = KeycloakRole::first_where(KeycloakRole::id.eq(mapping.role_id.as_str())).await?;

        if let Some(role) = role.filter(|role| !role.client_role) {
            names.extend(role.name);
        }
    }

    names.sort();

    Ok(names)
}
