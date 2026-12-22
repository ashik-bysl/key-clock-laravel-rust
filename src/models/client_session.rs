use laravel::model::model;

#[model(table = "client_session")]
pub struct ClientSession {
    pub id: String,
    pub client_id: Option<String>,
    pub redirect_uri: Option<String>,
    pub state: Option<String>,
    pub timestamp: Option<i32>,
    pub session_id: Option<String>,
    pub auth_method: Option<String>,
    pub realm_id: Option<String>,
    pub auth_user_id: Option<String>,
    pub current_action: Option<String>,
}
