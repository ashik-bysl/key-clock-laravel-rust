use laravel::model::model;

#[model(table = "admin_event_entity")]
pub struct AdminEventEntity {
    pub id: String,
    pub admin_event_time: Option<i64>,
    pub realm_id: Option<String>,
    pub operation_type: Option<String>,
    pub auth_realm_id: Option<String>,
    pub auth_client_id: Option<String>,
    pub auth_user_id: Option<String>,
    pub ip_address: Option<String>,
    pub resource_path: Option<String>,
    pub representation: Option<String>,
    pub error: Option<String>,
    pub resource_type: Option<String>,
}
