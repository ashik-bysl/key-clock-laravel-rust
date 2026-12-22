use laravel::model::model;

#[model(table = "event_entity")]
pub struct EventEntity {
    pub id: String,
    pub client_id: Option<String>,
    pub details_json: Option<String>,
    pub error: Option<String>,
    pub ip_address: Option<String>,
    pub realm_id: Option<String>,
    pub session_id: Option<String>,
    pub event_time: Option<i64>,
    pub r#type: Option<String>,
    pub user_id: Option<String>,
    pub details_json_long_value: Option<String>,
}
