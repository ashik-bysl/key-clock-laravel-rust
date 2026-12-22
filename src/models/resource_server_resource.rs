use laravel::model::model;

#[model(table = "resource_server_resource")]
pub struct ResourceServerResource {
    pub id: String,
    pub name: String,
    pub r#type: Option<String>,
    pub icon_uri: Option<String>,
    pub owner: String,
    pub resource_server_id: String,
    #[default]
    pub owner_managed_access: bool,
    pub display_name: Option<String>,
}
