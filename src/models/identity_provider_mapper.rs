use laravel::model::model;

#[model(table = "identity_provider_mapper")]
pub struct IdentityProviderMapper {
    pub id: String,
    pub name: String,
    pub idp_alias: String,
    pub idp_mapper_name: String,
    pub realm_id: String,
}
