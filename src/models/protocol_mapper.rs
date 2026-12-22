use laravel::model::model;

#[model(table = "protocol_mapper")]
pub struct ProtocolMapper {
    pub id: String,
    pub name: String,
    pub protocol: String,
    pub protocol_mapper_name: String,
    pub client_id: Option<String>,
    pub client_scope_id: Option<String>,
}
