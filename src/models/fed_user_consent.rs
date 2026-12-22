use laravel::model::model;

#[model(table = "fed_user_consent")]
pub struct FedUserConsent {
    pub id: String,
    pub client_id: Option<String>,
    pub user_id: String,
    pub realm_id: String,
    pub storage_provider_id: Option<String>,
    pub created_date: Option<i64>,
    pub last_updated_date: Option<i64>,
    pub client_storage_provider: Option<String>,
    pub external_client_id: Option<String>,
}
