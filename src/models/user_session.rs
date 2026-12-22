use laravel::model::model;

#[model(table = "user_session")]
pub struct UserSession {
    pub id: String,
    pub auth_method: Option<String>,
    pub ip_address: Option<String>,
    pub last_session_refresh: Option<i32>,
    pub login_username: Option<String>,
    pub realm_id: Option<String>,
    #[default]
    pub remember_me: bool,
    pub started: Option<i32>,
    pub user_id: Option<String>,
    pub user_session_state: Option<i32>,
    pub broker_session_id: Option<String>,
    pub broker_user_id: Option<String>,
}
