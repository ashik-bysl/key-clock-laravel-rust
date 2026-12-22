use laravel::model::model;

#[model(table = "client")]
pub struct Client {
    pub id: String,
    #[default]
    pub enabled: bool,
    #[default]
    pub full_scope_allowed: bool,
    pub client_id: Option<String>,
    pub not_before: Option<i32>,
    #[default]
    pub public_client: bool,
    #[serde(skip)]
    pub secret: Option<String>,
    pub base_url: Option<String>,
    #[default]
    pub bearer_only: bool,
    pub management_url: Option<String>,
    #[default]
    pub surrogate_auth_required: bool,
    pub realm_id: Option<String>,
    pub protocol: Option<String>,
    #[default]
    pub node_rereg_timeout: Option<i32>,
    #[default]
    pub frontchannel_logout: bool,
    #[default]
    pub consent_required: bool,
    pub name: Option<String>,
    #[default]
    pub service_accounts_enabled: bool,
    pub client_authenticator_type: Option<String>,
    pub root_url: Option<String>,
    pub description: Option<String>,
    #[serde(skip)]
    pub registration_token: Option<String>,
    #[default]
    pub standard_flow_enabled: bool,
    #[default]
    pub implicit_flow_enabled: bool,
    #[default]
    pub direct_access_grants_enabled: bool,
    #[default]
    pub always_display_in_console: bool,
}
