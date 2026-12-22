use laravel::model::model;

#[model(table = "realm")]
pub struct Realm {
    pub id: String,
    pub access_code_lifespan: Option<i32>,
    pub user_action_lifespan: Option<i32>,
    pub access_token_lifespan: Option<i32>,
    pub account_theme: Option<String>,
    pub admin_theme: Option<String>,
    pub email_theme: Option<String>,
    #[default]
    pub enabled: bool,
    #[default]
    pub events_enabled: bool,
    pub events_expiration: Option<i64>,
    pub login_theme: Option<String>,
    pub name: Option<String>,
    pub not_before: Option<i32>,
    pub password_policy: Option<String>,
    #[default]
    pub registration_allowed: bool,
    #[default]
    pub remember_me: bool,
    #[default]
    pub reset_password_allowed: bool,
    #[default]
    pub social: bool,
    pub ssl_required: Option<String>,
    pub sso_idle_timeout: Option<i32>,
    pub sso_max_lifespan: Option<i32>,
    #[default]
    pub update_profile_on_soc_login: bool,
    #[default]
    pub verify_email: bool,
    pub master_admin_client: Option<String>,
    pub login_lifespan: Option<i32>,
    #[default]
    pub internationalization_enabled: bool,
    pub default_locale: Option<String>,
    #[default]
    pub reg_email_as_username: bool,
    #[default]
    pub admin_events_enabled: bool,
    #[default]
    pub admin_events_details_enabled: bool,
    #[default]
    pub edit_username_allowed: bool,
    #[default]
    pub otp_policy_counter: Option<i32>,
    #[default]
    pub otp_policy_window: Option<i32>,
    #[default]
    pub otp_policy_period: Option<i32>,
    #[default]
    pub otp_policy_digits: Option<i32>,
    #[default]
    pub otp_policy_alg: Option<String>,
    #[default]
    pub otp_policy_type: Option<String>,
    pub browser_flow: Option<String>,
    pub registration_flow: Option<String>,
    pub direct_grant_flow: Option<String>,
    pub reset_credentials_flow: Option<String>,
    pub client_auth_flow: Option<String>,
    #[default]
    pub offline_session_idle_timeout: Option<i32>,
    #[default]
    pub revoke_refresh_token: bool,
    #[default]
    pub access_token_life_implicit: Option<i32>,
    #[default]
    pub login_with_email_allowed: bool,
    #[default]
    pub duplicate_emails_allowed: bool,
    pub docker_auth_flow: Option<String>,
    #[default]
    pub refresh_token_max_reuse: Option<i32>,
    #[default]
    pub allow_user_managed_access: bool,
    #[default]
    pub sso_max_lifespan_remember_me: i32,
    #[default]
    pub sso_idle_timeout_remember_me: i32,
    pub default_role: Option<String>,
}
