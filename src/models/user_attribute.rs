use laravel::model::model;

#[model(table = "user_attribute")]
pub struct UserAttribute {
    pub name: String,
    pub value: Option<String>,
    pub user_id: String,
    #[default]
    pub id: String,
}
