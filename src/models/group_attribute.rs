use laravel::model::model;

#[model(table = "group_attribute")]
pub struct GroupAttribute {
    #[default]
    pub id: String,
    pub name: String,
    pub value: Option<String>,
    pub group_id: String,
}
