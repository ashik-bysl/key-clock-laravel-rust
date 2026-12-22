use laravel::model::model;

#[model(table = "resource_server_policy")]
pub struct ResourceServerPolicy {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub r#type: String,
    pub decision_strategy: Option<i16>,
    pub logic: Option<i16>,
    pub resource_server_id: String,
    pub owner: Option<String>,
}
