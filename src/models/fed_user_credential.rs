use laravel::model::model;

#[model(table = "fed_user_credential")]
pub struct FedUserCredential {
    pub id: String,
    #[serde(skip)]
    pub salt: Option<Vec<u8>>,
    pub r#type: Option<String>,
    pub created_date: Option<i64>,
    pub user_id: String,
    pub realm_id: String,
    pub storage_provider_id: Option<String>,
    pub user_label: Option<String>,
    #[serde(skip)]
    pub secret_data: Option<String>,
    #[serde(skip)]
    pub credential_data: Option<String>,
    pub priority: Option<i32>,
}
