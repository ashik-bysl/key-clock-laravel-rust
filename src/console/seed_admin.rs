use laravel::console::{Console, command};

use crate::actions::auth::seed::seed_admin;

/// Create the master realm, its admin user, and the admin-cli client. Safe to run twice...
#[command("keycloak:seed-admin")]
async fn seed_admin_command(console: &mut Console) -> laravel::Result<()> {
    let password = match std::env::var("KEYCLOAK_ADMIN_PASSWORD") {
        Ok(password) if !password.is_empty() => password,
        _ => console.password("Admin password").required(true).await?,
    };

    let seeded = seed_admin(&password).await?;

    console.line(format!("realm:  {}", seeded.realm_id));
    console.line(format!("user:   {}", seeded.user_id));
    console.line(format!("client: {}", seeded.client_id));
    console.line("The password applies only when the admin user is first created.");

    Ok(())
}
