use laravel::model::model;

#[model(table = "role_attribute")]
pub struct RoleAttribute {
    pub id: String,
    pub role_id: String,
    pub name: String,
    pub value: Option<String>,
}
