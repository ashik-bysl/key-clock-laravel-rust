use laravel::model::model;
use laravel::time::Timestamp;

#[model(table = "databasechangeloglock")]
pub struct Databasechangeloglock {
    pub id: i32,
    pub locked: bool,
    pub lockgranted: Option<Timestamp>,
    pub lockedby: Option<String>,
}
