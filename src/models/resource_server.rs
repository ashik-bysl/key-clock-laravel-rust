use laravel::model::model;

#[model(table = "resource_server")]
pub struct ResourceServer {
    pub id: String,
    #[default]
    pub allow_rs_remote_mgmt: bool,
    pub policy_enforce_mode: i16,
    #[default]
    pub decision_strategy: i16,
}
