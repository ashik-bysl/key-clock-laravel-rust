use laravel::model::model;

#[model(table = "resource_server_scope")]
pub struct ResourceServerScope {
    pub id: String,
    pub name: String,
    pub icon_uri: Option<String>,
    pub resource_server_id: String,
    pub display_name: Option<String>,
}
