use laravel::model::model;

#[model(table = "identity_provider")]
pub struct IdentityProvider {
    #[key]
    pub internal_id: String,
    #[default]
    pub enabled: bool,
    pub provider_alias: Option<String>,
    pub provider_id: Option<String>,
    #[default]
    pub store_token: bool,
    #[default]
    pub authenticate_by_default: bool,
    pub realm_id: Option<String>,
    #[default]
    pub add_token_role: bool,
    #[default]
    pub trust_email: bool,
    pub first_broker_login_flow_id: Option<String>,
    pub post_broker_login_flow_id: Option<String>,
    pub provider_display_name: Option<String>,
    #[default]
    pub link_only: bool,
}
