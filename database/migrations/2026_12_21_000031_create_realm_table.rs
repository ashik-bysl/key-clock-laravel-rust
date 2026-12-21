use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "realm" (
  "id" varchar(36) PRIMARY KEY NOT NULL,
  "access_code_lifespan" integer,
  "user_action_lifespan" integer,
  "access_token_lifespan" integer,
  "account_theme" varchar(255),
  "admin_theme" varchar(255),
  "email_theme" varchar(255),
  "enabled" boolean NOT NULL DEFAULT false,
  "events_enabled" boolean NOT NULL DEFAULT false,
  "events_expiration" bigint,
  "login_theme" varchar(255),
  "name" varchar(255) UNIQUE,
  "not_before" integer,
  "password_policy" varchar(2550),
  "registration_allowed" boolean NOT NULL DEFAULT false,
  "remember_me" boolean NOT NULL DEFAULT false,
  "reset_password_allowed" boolean NOT NULL DEFAULT false,
  "social" boolean NOT NULL DEFAULT false,
  "ssl_required" varchar(255),
  "sso_idle_timeout" integer,
  "sso_max_lifespan" integer,
  "update_profile_on_soc_login" boolean NOT NULL DEFAULT false,
  "verify_email" boolean NOT NULL DEFAULT false,
  "master_admin_client" varchar(36),
  "login_lifespan" integer,
  "internationalization_enabled" boolean NOT NULL DEFAULT false,
  "default_locale" varchar(255),
  "reg_email_as_username" boolean NOT NULL DEFAULT false,
  "admin_events_enabled" boolean NOT NULL DEFAULT false,
  "admin_events_details_enabled" boolean NOT NULL DEFAULT false,
  "edit_username_allowed" boolean NOT NULL DEFAULT false,
  "otp_policy_counter" integer DEFAULT 0,
  "otp_policy_window" integer DEFAULT 1,
  "otp_policy_period" integer DEFAULT 30,
  "otp_policy_digits" integer DEFAULT 6,
  "otp_policy_alg" varchar(36) DEFAULT 'HmacSHA1',
  "otp_policy_type" varchar(36) DEFAULT 'totp',
  "browser_flow" varchar(36),
  "registration_flow" varchar(36),
  "direct_grant_flow" varchar(36),
  "reset_credentials_flow" varchar(36),
  "client_auth_flow" varchar(36),
  "offline_session_idle_timeout" integer DEFAULT 0,
  "revoke_refresh_token" boolean NOT NULL DEFAULT false,
  "access_token_life_implicit" integer DEFAULT 0,
  "login_with_email_allowed" boolean NOT NULL DEFAULT true,
  "duplicate_emails_allowed" boolean NOT NULL DEFAULT false,
  "docker_auth_flow" varchar(36),
  "refresh_token_max_reuse" integer DEFAULT 0,
  "allow_user_managed_access" boolean NOT NULL DEFAULT false,
  "sso_max_lifespan_remember_me" integer NOT NULL DEFAULT 0,
  "sso_idle_timeout_remember_me" integer NOT NULL DEFAULT 0,
  "default_role" varchar(255)
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_realm_master_adm_cli" ON "realm" USING BTREE ("master_admin_client")"#,
    )
    .statement()
    .await?;

    Ok(())
}
