use laravel::model::model;

#[model(table = "credential")]
pub struct Credential {
    pub id: String,
    #[serde(skip)]
    pub salt: Option<Vec<u8>>,
    pub r#type: Option<String>,
    pub user_id: Option<String>,
    pub created_date: Option<i64>,
    pub user_label: Option<String>,
    #[serde(skip)]
    pub secret_data: Option<String>,
    #[serde(skip)]
    pub credential_data: Option<String>,
    pub priority: Option<i32>,
}
