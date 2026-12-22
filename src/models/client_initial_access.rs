use laravel::model::model;

#[model(table = "client_initial_access")]
pub struct ClientInitialAccess {
    pub id: String,
    pub realm_id: String,
    pub timestamp: Option<i32>,
    pub expiration: Option<i32>,
    pub count: Option<i32>,
    pub remaining_count: Option<i32>,
}
