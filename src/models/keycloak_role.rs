use laravel::model::model;

#[model(table = "keycloak_role")]
pub struct KeycloakRole {
    pub id: String,
    pub client_realm_constraint: Option<String>,
    #[default]
    pub client_role: bool,
    pub description: Option<String>,
    pub name: Option<String>,
    pub realm_id: Option<String>,
    pub client: Option<String>,
    pub realm: Option<String>,
}
