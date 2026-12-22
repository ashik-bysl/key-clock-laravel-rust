use laravel::model::model;

#[model(table = "authentication_flow")]
pub struct AuthenticationFlow {
    pub id: String,
    pub alias: Option<String>,
    pub description: Option<String>,
    pub realm_id: Option<String>,
    #[default]
    pub provider_id: String,
    #[default]
    pub top_level: bool,
    #[default]
    pub built_in: bool,
}
