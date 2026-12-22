use laravel::model::model;

#[model(table = "migration_model")]
pub struct MigrationModel {
    pub id: String,
    pub version: Option<String>,
    #[default]
    pub update_time: i64,
}
