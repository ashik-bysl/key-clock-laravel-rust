use crate::models::UserEntity;

pub async fn user_in_realm(realm_id: &str, user_id: &str) -> laravel::Result<Option<UserEntity>> {
    UserEntity::query()
        .filter(UserEntity::id.eq(user_id))
        .filter(UserEntity::realm_id.eq(realm_id))
        .first()
        .await
}
