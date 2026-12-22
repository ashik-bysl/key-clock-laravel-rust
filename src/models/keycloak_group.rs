use laravel::model::model;

#[model(table = "keycloak_group")]
pub struct KeycloakGroup {
    pub id: String,
    pub name: Option<String>,
    pub parent_group: String,
    pub realm_id: Option<String>,
}
