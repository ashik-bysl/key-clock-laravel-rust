use laravel::model::model;

#[model(table = "resource_attribute")]
pub struct ResourceAttribute {
    #[default]
    pub id: String,
    pub name: String,
    pub value: Option<String>,
    pub resource_id: String,
}
