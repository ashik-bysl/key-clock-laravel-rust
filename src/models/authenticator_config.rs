use laravel::model::model;

#[model(table = "authenticator_config")]
pub struct AuthenticatorConfig {
    pub id: String,
    pub alias: Option<String>,
    pub realm_id: Option<String>,
}
