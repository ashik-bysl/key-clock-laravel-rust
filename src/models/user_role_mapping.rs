use laravel::model::model;

#[model(table = "user_role_mapping")]
pub struct UserRoleMapping {
    #[key]
    pub role_id: String,
    pub user_id: String,
}
