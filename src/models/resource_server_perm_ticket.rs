use laravel::model::model;

#[model(table = "resource_server_perm_ticket")]
pub struct ResourceServerPermTicket {
    pub id: String,
    pub owner: String,
    pub requester: String,
    pub created_timestamp: i64,
    pub granted_timestamp: Option<i64>,
    pub resource_id: String,
    pub scope_id: Option<String>,
    pub resource_server_id: String,
    pub policy_id: Option<String>,
}
