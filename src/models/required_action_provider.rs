use laravel::model::model;

#[model(table = "required_action_provider")]
pub struct RequiredActionProvider {
    pub id: String,
    pub alias: Option<String>,
    pub name: Option<String>,
    pub realm_id: Option<String>,
    #[default]
    pub enabled: bool,
    #[default]
    pub default_action: bool,
    pub provider_id: Option<String>,
    pub priority: Option<i32>,
}
