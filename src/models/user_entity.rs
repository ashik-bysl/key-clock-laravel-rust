use laravel::model::model;

#[model(table = "user_entity")]
pub struct UserEntity {
    pub id: String,
    pub email: Option<String>,
    pub email_constraint: Option<String>,
    #[default]
    pub email_verified: bool,
    #[default]
    pub enabled: bool,
    pub federation_link: Option<String>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub realm_id: Option<String>,
    pub username: Option<String>,
    pub created_timestamp: Option<i64>,
    pub service_account_client_link: Option<String>,
    #[default]
    pub not_before: i32,
}
