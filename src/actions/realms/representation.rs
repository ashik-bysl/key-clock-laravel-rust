use laravel::db::{self, col, values};
use serde_json::{Map, Value, json};

use crate::models::{Realm, RealmAttribute};
use laravel::model::create;

#[derive(Clone, Copy, PartialEq)]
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

trait FromJson: Sized {
    const KIND: Kind;

    fn from_json(value: &Value) -> Option<Self>;
}

impl FromJson for bool {
    const KIND: Kind = Kind::Bool;

    fn from_json(value: &Value) -> Option<Self> {
        value.as_bool()
    }
}

impl FromJson for i32 {
    const KIND: Kind = Kind::Int;

    fn from_json(value: &Value) -> Option<Self> {
        value.as_i64().and_then(|number| i32::try_from(number).ok())
    }
}

impl FromJson for i64 {
    const KIND: Kind = Kind::Long;

    fn from_json(value: &Value) -> Option<Self> {
        value.as_i64()
    }
}

impl FromJson for String {
    const KIND: Kind = Kind::Str;

    fn from_json(value: &Value) -> Option<Self> {
        value.as_str().map(str::to_string)
    }
}

macro_rules! realm_columns {
    ($($key:literal => $field:ident : $ty:ty),+ $(,)?) => {
        const COLUMNS: &[(&str, Kind)] = &[$(($key, <$ty as FromJson>::KIND)),+];

        fn read_columns(realm: &Realm, out: &mut Map<String, Value>) {
            $(
                let value = json!(realm.$field);
                if !value.is_null() {
                    out.insert($key.to_string(), value);
                }
            )+
        }

        async fn write_columns(realm_id: &str, body: &Map<String, Value>) -> laravel::Result<()> {
            $(
                if let Some(value) = body.get($key).filter(|value| !value.is_null()) {
                    let value = <$ty as FromJson>::from_json(value).expect("validated before writing");

                    db::table("realm")
                        .filter(col("id").eq(realm_id))
                        .update(values! { $field: value })
                        .await?;
                }
            )+

            Ok(())
        }
    };
}

realm_columns! {
    "accessCodeLifespan" => access_code_lifespan: i32,
    "accessCodeLifespanUserAction" => user_action_lifespan: i32,
    "accessCodeLifespanLogin" => login_lifespan: i32,
    "accessTokenLifespan" => access_token_lifespan: i32,
    "accessTokenLifespanForImplicitFlow" => access_token_life_implicit: i32,
    "accountTheme" => account_theme: String,
    "adminTheme" => admin_theme: String,
    "emailTheme" => email_theme: String,
    "loginTheme" => login_theme: String,
    "enabled" => enabled: bool,
    "eventsEnabled" => events_enabled: bool,
    "eventsExpiration" => events_expiration: i64,
    "notBefore" => not_before: i32,
    "passwordPolicy" => password_policy: String,
    "registrationAllowed" => registration_allowed: bool,
    "registrationEmailAsUsername" => reg_email_as_username: bool,
    "rememberMe" => remember_me: bool,
    "resetPasswordAllowed" => reset_password_allowed: bool,
    "sslRequired" => ssl_required: String,
    "ssoSessionIdleTimeout" => sso_idle_timeout: i32,
    "ssoSessionMaxLifespan" => sso_max_lifespan: i32,
    "ssoSessionIdleTimeoutRememberMe" => sso_idle_timeout_remember_me: i32,
    "ssoSessionMaxLifespanRememberMe" => sso_max_lifespan_remember_me: i32,
    "updateProfileOnInitialSocialLogin" => update_profile_on_soc_login: bool,
    "verifyEmail" => verify_email: bool,
    "internationalizationEnabled" => internationalization_enabled: bool,
    "defaultLocale" => default_locale: String,
    "adminEventsEnabled" => admin_events_enabled: bool,
    "adminEventsDetailsEnabled" => admin_events_details_enabled: bool,
    "editUsernameAllowed" => edit_username_allowed: bool,
    "otpPolicyInitialCounter" => otp_policy_counter: i32,
    "otpPolicyLookAheadWindow" => otp_policy_window: i32,
    "otpPolicyPeriod" => otp_policy_period: i32,
    "otpPolicyDigits" => otp_policy_digits: i32,
    "otpPolicyAlgorithm" => otp_policy_alg: String,
    "otpPolicyType" => otp_policy_type: String,
    "offlineSessionIdleTimeout" => offline_session_idle_timeout: i32,
    "revokeRefreshToken" => revoke_refresh_token: bool,
    "loginWithEmailAllowed" => login_with_email_allowed: bool,
    "duplicateEmailsAllowed" => duplicate_emails_allowed: bool,
    "refreshTokenMaxReuse" => refresh_token_max_reuse: i32,
    "userManagedAccessAllowed" => allow_user_managed_access: bool,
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

pub fn validate(body: &Value) -> Result<(), String> {
    let Some(body) = body.as_object() else {
        return Err("The body must be a JSON object.".to_string());
    };

    for (key, kind) in COLUMNS.iter().chain(ATTRIBUTES) {
        let Some(value) = body.get(*key).filter(|value| !value.is_null()) else {
            continue;
        };

        if !matches_kind(*kind, value) {
            return Err(format!("Invalid value for {key}."));
        }

        if let Some(text) = value.as_str()
            && (text.contains('\0') || (COLUMNS.iter().any(|(column, _)| column == key) && too_long(key, text)))
        {
            return Err(format!("Invalid value for {key}."));
        }
    }

    match body.get("realm") {
        None | Some(Value::Null) => {}
        Some(Value::String(name)) if valid_name(name) => {}
        Some(_) => return Err("Invalid realm name.".to_string()),
    }

    match body.get("attributes") {
        None | Some(Value::Null) => {}
        Some(Value::Object(entries)) => {
            for (name, value) in entries {
                let storable = value.is_null() || is_scalar(value);

                if !storable
                    || name.chars().count() > 255
                    || name.contains('\0')
                    || value.as_str().is_some_and(|text| text.contains('\0'))
                {
                    return Err(format!("Invalid value for attribute {name}."));
                }
            }
        }
        Some(_) => return Err("Invalid value for attributes.".to_string()),
    }

    Ok(())
}

fn valid_name(name: &str) -> bool {
    !name.trim().is_empty()
        && name.chars().count() <= 255
        && name != "."
        && name != ".."
        && !name.contains('/')
        && !name.chars().any(char::is_control)
}

fn too_long(key: &str, text: &str) -> bool {
    let limit = match key {
        "otpPolicyAlgorithm" | "otpPolicyType" => 36,
        "passwordPolicy" => 2550,
        _ => 255,
    };

    text.chars().count() > limit
}

fn matches_kind(kind: Kind, value: &Value) -> bool {
    match kind {
        Kind::Bool => value.is_boolean(),
        Kind::Int => <i32 as FromJson>::from_json(value).is_some(),
        Kind::Long => value.as_i64().is_some(),
        Kind::Str => value.is_string(),
    }
}

fn is_scalar(value: &Value) -> bool {
    value.is_string() || value.is_number() || value.is_boolean()
}

pub async fn write(realm_id: &str, body: &Map<String, Value>) -> laravel::Result<()> {
    write_columns(realm_id, body).await?;

    for (name, _) in ATTRIBUTES {
        if let Some(value) = body.get(*name) {
            set_attribute(realm_id, name, value).await?;
        }
    }

    if let Some(Value::Object(entries)) = body.get("attributes") {
        for (name, value) in entries {
            set_attribute(realm_id, name, value).await?;
        }
    }

    Ok(())
}

async fn set_attribute(realm_id: &str, name: &str, value: &Value) -> laravel::Result<()> {
    RealmAttribute::query()
        .filter(RealmAttribute::realm_id.eq(realm_id))
        .filter(RealmAttribute::name.eq(name))
        .delete()
        .await?;

    let text = match value {
        Value::Null => return Ok(()),
        Value::String(text) => text.clone(),
        other => other.to_string(),
    };

    create!(RealmAttribute {
        name: name,
        realm_id: realm_id,
        value: text
    })
    .await?;

    Ok(())
}
