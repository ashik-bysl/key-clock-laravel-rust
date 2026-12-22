use laravel::model::model;

#[model(table = "fed_user_attribute")]
pub struct FedUserAttribute {
    pub id: String,
    pub name: String,
    pub user_id: String,
    pub realm_id: String,
    pub storage_provider_id: Option<String>,
    pub value: Option<String>,
}
