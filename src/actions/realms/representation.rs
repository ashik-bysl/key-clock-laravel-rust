use serde_json::{Map, Value, json};

use crate::models::{Realm, RealmAttribute};

#[derive(Clone, Copy)]
pub enum Kind {
    Bool,
    Int,
    Long,
    Str,
}

const BRIEF: [&str; 5] = ["id", "realm", "displayName", "displayNameHtml", "enabled"];

const ATTRIBUTES: &[(&str, Kind)] = &[
    ("displayName", Kind::Str),
    ("displayNameHtml", Kind::Str),
    ("bruteForceProtected", Kind::Bool),
    ("permanentLockout", Kind::Bool),
    ("failureFactor", Kind::Int),
    ("maxFailureWaitSeconds", Kind::Int),
    ("minimumQuickLoginWaitSeconds", Kind::Int),
    ("waitIncrementSeconds", Kind::Int),
    ("quickLoginCheckMilliSeconds", Kind::Long),
    ("maxDeltaTimeSeconds", Kind::Int),
    ("actionTokenGeneratedByAdminLifespan", Kind::Int),
    ("actionTokenGeneratedByUserLifespan", Kind::Int),
    ("offlineSessionMaxLifespanEnabled", Kind::Bool),
    ("offlineSessionMaxLifespan", Kind::Int),
    ("clientSessionIdleTimeout", Kind::Int),
    ("clientSessionMaxLifespan", Kind::Int),
    ("organizationsEnabled", Kind::Bool),
    ("adminPermissionsEnabled", Kind::Bool),
];

macro_rules! realm_columns {
    ($($key:literal => $field:ident : $kind:ident),+ $(,)?) => {
        fn read_columns(realm: &Realm, out: &mut Map<String, Value>) {
            $(
                let value = json!(realm.$field);
                if !value.is_null() {
                    out.insert($key.to_string(), value);
                }
            )+
        }
    };
}

realm_columns! {
    "accessCodeLifespan" => access_code_lifespan: Int,
    "accessCodeLifespanUserAction" => user_action_lifespan: Int,
    "accessCodeLifespanLogin" => login_lifespan: Int,
    "accessTokenLifespan" => access_token_lifespan: Int,
    "accessTokenLifespanForImplicitFlow" => access_token_life_implicit: Int,
    "accountTheme" => account_theme: Str,
    "adminTheme" => admin_theme: Str,
    "emailTheme" => email_theme: Str,
    "loginTheme" => login_theme: Str,
    "enabled" => enabled: Bool,
    "eventsEnabled" => events_enabled: Bool,
    "eventsExpiration" => events_expiration: Long,
    "notBefore" => not_before: Int,
    "passwordPolicy" => password_policy: Str,
    "registrationAllowed" => registration_allowed: Bool,
    "registrationEmailAsUsername" => reg_email_as_username: Bool,
    "rememberMe" => remember_me: Bool,
    "resetPasswordAllowed" => reset_password_allowed: Bool,
    "sslRequired" => ssl_required: Str,
    "ssoSessionIdleTimeout" => sso_idle_timeout: Int,
    "ssoSessionMaxLifespan" => sso_max_lifespan: Int,
    "ssoSessionIdleTimeoutRememberMe" => sso_idle_timeout_remember_me: Int,
    "ssoSessionMaxLifespanRememberMe" => sso_max_lifespan_remember_me: Int,
    "updateProfileOnInitialSocialLogin" => update_profile_on_soc_login: Bool,
    "verifyEmail" => verify_email: Bool,
    "internationalizationEnabled" => internationalization_enabled: Bool,
    "defaultLocale" => default_locale: Str,
    "adminEventsEnabled" => admin_events_enabled: Bool,
    "adminEventsDetailsEnabled" => admin_events_details_enabled: Bool,
    "editUsernameAllowed" => edit_username_allowed: Bool,
    "otpPolicyInitialCounter" => otp_policy_counter: Int,
    "otpPolicyLookAheadWindow" => otp_policy_window: Int,
    "otpPolicyPeriod" => otp_policy_period: Int,
    "otpPolicyDigits" => otp_policy_digits: Int,
    "otpPolicyAlgorithm" => otp_policy_alg: Str,
    "otpPolicyType" => otp_policy_type: Str,
    "offlineSessionIdleTimeout" => offline_session_idle_timeout: Int,
    "revokeRefreshToken" => revoke_refresh_token: Bool,
    "loginWithEmailAllowed" => login_with_email_allowed: Bool,
    "duplicateEmailsAllowed" => duplicate_emails_allowed: Bool,
    "refreshTokenMaxReuse" => refresh_token_max_reuse: Int,
    "userManagedAccessAllowed" => allow_user_managed_access: Bool,
}

pub async fn realm_json(realm: &Realm, brief: bool) -> laravel::Result<Value> {
    let mut out = Map::new();
    out.insert("id".to_string(), json!(realm.id));
    out.insert("realm".to_string(), json!(realm.name));
    read_columns(realm, &mut out);

    let rows = RealmAttribute::query()
        .filter(RealmAttribute::realm_id.eq(realm.id.as_str()))
        .order_by(RealmAttribute::name)
        .get()
        .await?;
    let mut free = Map::new();

    for row in rows {
        let Some(value) = row.value else { continue };

        match ATTRIBUTES.iter().find(|(name, _)| *name == row.name) {
            Some((name, kind)) => {
                out.insert(name.to_string(), typed(*kind, &value));
            }
            None => {
                free.insert(row.name, Value::String(value));
            }
        }
    }

    if brief {
        out.retain(|key, _| BRIEF.contains(&key.as_str()));
    } else {
        out.insert("attributes".to_string(), Value::Object(free));
    }

    Ok(Value::Object(out))
}

fn typed(kind: Kind, value: &str) -> Value {
    match kind {
        Kind::Bool => json!(value == "true"),
        Kind::Int | Kind::Long => value
            .parse::<i64>()
            .map_or_else(|_| json!(value), |number| json!(number)),
        Kind::Str => json!(value),
    }
}
