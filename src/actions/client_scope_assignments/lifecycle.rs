use laravel::db::{self, col, values};

use super::representation::{client_protocol, scope_protocol};
use crate::actions::client_scopes::lookup::scope_in_realm;
use crate::actions::clients::lookup::client_in_realm;
use crate::actions::realms::lifecycle::lock_realm;

pub enum AssignOutcome {
    Done,
    NotFound(&'static str),
    ProtocolMismatch,
}

/// Assigns the scope to the client as default or optional, switching the flag when it has the other one.
pub async fn assign(realm_id: &str, client_id: &str, scope_id: &str, default: bool) -> laravel::Result<AssignOutcome> {
    db::transaction(async |_| {
        if !lock_realm(realm_id).await? {
            return Ok(AssignOutcome::NotFound("Realm not found."));
        }

        let Some(client) = client_in_realm(realm_id, client_id).await? else {
            return Ok(AssignOutcome::NotFound("Client not found."));
        };

        let Some(scope) = scope_in_realm(realm_id, scope_id).await? else {
            return Ok(AssignOutcome::NotFound("Client scope not found."));
        };

        if client_protocol(&client) != scope_protocol(&scope) {
            return Ok(AssignOutcome::ProtocolMismatch);
        }

        let row = db::table("client_scope_client")
            .filter(col("client_id").eq(client.id.as_str()))
            .filter(col("scope_id").eq(scope.id.as_str()));

        if row.exists().await? {
            row.update(values! { default_scope: default }).await?;
        } else {
            db::table("client_scope_client")
                .insert(values! { client_id: client.id.as_str(), scope_id: scope.id.as_str(), default_scope: default })
                .await?;
        }

        Ok(AssignOutcome::Done)
    })
    .await
}

/// Removes the assignment only when the client has the scope with this flag.
pub async fn unassign(
    realm_id: &str,
    client_id: &str,
    scope_id: &str,
    default: bool,
) -> laravel::Result<AssignOutcome> {
    db::transaction(async |_| {
        if !lock_realm(realm_id).await? {
            return Ok(AssignOutcome::NotFound("Realm not found."));
        }

        let Some(client) = client_in_realm(realm_id, client_id).await? else {
            return Ok(AssignOutcome::NotFound("Client not found."));
        };

        let Some(scope) = scope_in_realm(realm_id, scope_id).await? else {
            return Ok(AssignOutcome::NotFound("Client scope not found."));
        };

        let removed = db::table("client_scope_client")
            .filter(col("client_id").eq(client.id.as_str()))
            .filter(col("scope_id").eq(scope.id.as_str()))
            .filter(col("default_scope").eq(default))
            .delete()
            .await?;

        Ok(if removed > 0 {
            AssignOutcome::Done
        } else {
            AssignOutcome::NotFound("Client scope not assigned.")
        })
    })
    .await
}
