use laravel::model::model;

#[model(table = "user_federation_provider")]
pub struct UserFederationProvider {
    pub id: String,
    pub changed_sync_period: Option<i32>,
    pub display_name: Option<String>,
    pub full_sync_period: Option<i32>,
    pub last_sync: Option<i32>,
    pub priority: Option<i32>,
    pub provider_name: Option<String>,
    pub realm_id: Option<String>,
}
