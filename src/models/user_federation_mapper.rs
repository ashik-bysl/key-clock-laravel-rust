use laravel::model::model;

#[model(table = "user_federation_mapper")]
pub struct UserFederationMapper {
    pub id: String,
    pub name: String,
    pub federation_provider_id: String,
    pub federation_mapper_type: String,
    pub realm_id: String,
}
