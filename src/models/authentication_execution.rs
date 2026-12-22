use laravel::model::model;

#[model(table = "authentication_execution")]
pub struct AuthenticationExecution {
    pub id: String,
    pub alias: Option<String>,
    pub authenticator: Option<String>,
    pub realm_id: Option<String>,
    pub flow_id: Option<String>,
    pub requirement: Option<i32>,
    pub priority: Option<i32>,
    #[default]
    pub authenticator_flow: bool,
    pub auth_flow_id: Option<String>,
    pub auth_config: Option<String>,
}
