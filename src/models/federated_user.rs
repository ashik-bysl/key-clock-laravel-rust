use laravel::model::model;

#[model(table = "federated_user")]
pub struct FederatedUser {
    pub id: String,
    pub storage_provider_id: Option<String>,
    pub realm_id: String,
}
