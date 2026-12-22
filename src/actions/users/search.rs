use laravel::db::{self, col};
use laravel::time::civil::Date;

use crate::models::UserEntity;

const DEFAULT_MAX: i64 = 100;
const LARGEST_MAX: i64 = 1000;

#[derive(Default)]
pub struct UserFilter {
    pub username: Option<String>,
    pub email: Option<String>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub search: Option<String>,
    pub enabled: Option<bool>,
    pub email_verified: Option<bool>,
    pub exact: bool,
    pub idp_alias: Option<String>,
    pub idp_user_id: Option<String>,
    pub created_after: Option<String>,
    pub created_before: Option<String>,
    pub q: Option<String>,
}

pub async fn find(
    realm_id: &str,
    filter: &UserFilter,
    first: Option<i64>,
    max: Option<i64>,
) -> laravel::Result<Result<Vec<UserEntity>, String>> {
    let query = match build(realm_id, filter) {
        Ok(query) => query,
        Err(message) => return Ok(Err(message)),
    };
    let max = max.filter(|max| *max > 0).unwrap_or(DEFAULT_MAX).min(LARGEST_MAX);
    let first = first.filter(|first| *first > 0).unwrap_or(0);

    let users = query
        .order_by("username")
        .limit(max as u64)
        .offset(first as u64)
        .get::<UserEntity>()
        .await?;

    Ok(Ok(users))
}

pub async fn count(realm_id: &str, filter: &UserFilter) -> laravel::Result<Result<u64, String>> {
    match build(realm_id, filter) {
        Ok(query) => Ok(Ok(query.count().await?)),
        Err(message) => Ok(Err(message)),
    }
}

fn build(realm_id: &str, filter: &UserFilter) -> Result<db::Builder, String> {
    let texts = [
        &filter.username,
        &filter.email,
        &filter.first_name,
        &filter.last_name,
        &filter.search,
        &filter.idp_alias,
        &filter.idp_user_id,
        &filter.q,
    ];

    if texts.into_iter().flatten().any(|text| text.contains('\0')) {
        return Err("Filter values cannot contain NUL.".to_string());
    }

    let mut query = db::table("user_entity").filter(col("realm_id").eq(realm_id));

    for (column, value) in [
        ("username", &filter.username),
        ("email", &filter.email),
        ("first_name", &filter.first_name),
        ("last_name", &filter.last_name),
    ] {
        let Some(value) = value else { continue };

        query = if filter.exact {
            query.filter(col(column).like(escape_like(value)))
        } else {
            query.filter(col(column).contains(value.as_str()))
        };
    }

    if let Some(search) = &filter.search {
        query = query.filter(search_condition(search));
    }

    if let Some(enabled) = filter.enabled {
        query = query.filter(col("enabled").eq(enabled));
    }

    if let Some(verified) = filter.email_verified {
        query = query.filter(col("email_verified").eq(verified));
    }

    if let Some(after) = &filter.created_after {
        query = query.filter(col("created_timestamp").ge(timestamp(after, false)?));
    }

    if let Some(before) = &filter.created_before {
        query = query.filter(col("created_timestamp").le(timestamp(before, true)?));
    }

    if filter.idp_alias.is_some() || filter.idp_user_id.is_some() {
        let mut links =
            db::table("federated_identity").filter(col("federated_identity.user_id").eq(col("user_entity.id")));

        if let Some(alias) = &filter.idp_alias {
            links = links.filter(col("identity_provider").eq(alias.as_str()));
        }

        if let Some(id) = &filter.idp_user_id {
            links = links.filter(col("federated_user_id").eq(id.as_str()));
        }

        query = query.filter(db::exists(links));
    }

    if let Some(q) = &filter.q {
        for pair in q.split_whitespace() {
            let (name, value) = pair
                .split_once(':')
                .filter(|(name, _)| !name.is_empty())
                .ok_or_else(|| format!("Invalid attribute query: {pair}."))?;

            query = query.filter(db::exists(
                db::table("user_attribute")
                    .filter(col("user_attribute.user_id").eq(col("user_entity.id")))
                    .filter(col("name").eq(name))
                    .filter(col("value").eq(value)),
            ));
        }
    }

    Ok(query)
}

fn search_condition(search: &str) -> db::Condition {
    let columns = ["username", "email", "first_name", "last_name"];

    if let Some(exact) = search.strip_prefix('"').and_then(|rest| rest.strip_suffix('"')) {
        let pattern = escape_like(exact);

        return db::any_present(columns.map(|column| Some(col(column).like(pattern.as_str())))).expect("not empty");
    }

    let trimmed_start = search.trim_start_matches('*');
    let infix = trimmed_start.len() != search.len();
    let term = trimmed_start.trim_end_matches('*');

    db::any_present(columns.map(|column| {
        Some(if infix {
            col(column).contains(term)
        } else {
            col(column).starts_with(term)
        })
    }))
    .expect("not empty")
}

fn timestamp(value: &str, end_of_day: bool) -> Result<i64, String> {
    if let Ok(millis) = value.parse::<i64>() {
        return Ok(millis);
    }

    let invalid = || format!("Invalid date: {value}.");
    let date: Date = value.parse().map_err(|_| invalid())?;
    let day = if end_of_day {
        date.tomorrow().map_err(|_| invalid())?
    } else {
        date
    };
    let start = day
        .at(0, 0, 0, 0)
        .in_tz("UTC")
        .map_err(|_| invalid())?
        .timestamp()
        .as_millisecond();

    Ok(if end_of_day { start - 1 } else { start })
}

fn escape_like(value: &str) -> String {
    value.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_")
}
