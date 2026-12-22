use laravel::model::model;

#[model(table = "realm_attribute")]
pub struct RealmAttribute {
    #[key]
    pub name: String,
    pub realm_id: String,
    pub value: Option<String>,
}
