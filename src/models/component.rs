use laravel::model::model;

#[model(table = "component")]
pub struct Component {
    pub id: String,
    pub name: Option<String>,
    pub parent_id: Option<String>,
    pub provider_id: Option<String>,
    pub provider_type: Option<String>,
    pub realm_id: Option<String>,
    pub sub_type: Option<String>,
}
