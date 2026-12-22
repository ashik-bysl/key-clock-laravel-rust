use crate::models::Realm;

pub async fn realm_by_name(name: &str) -> laravel::Result<Option<Realm>> {
    Realm::first_where(Realm::name.eq(name)).await
}
