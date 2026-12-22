use laravel::model::model;

#[model(table = "component_config")]
pub struct ComponentConfig {
    pub id: String,
    pub component_id: String,
    pub name: String,
    pub value: Option<String>,
}
