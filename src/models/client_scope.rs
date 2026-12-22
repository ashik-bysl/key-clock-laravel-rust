use laravel::model::model;

#[model(table = "client_scope")]
pub struct ClientScope {
    pub id: String,
    pub name: Option<String>,
    pub realm_id: Option<String>,
    pub description: Option<String>,
    pub protocol: Option<String>,
}
