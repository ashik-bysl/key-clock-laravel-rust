use laravel::db::{self, col};

use crate::models::KeycloakGroup;

use super::tree::TOP_LEVEL;

const DEFAULT_MAX: i64 = 100;
const LARGEST_MAX: i64 = 1000;
const MOST_Q_PAIRS: usize = 20;

#[derive(Default)]
pub struct GroupFilter {
    pub search: Option<String>,
    pub exact: bool,
    pub q: Option<String>,
}

impl GroupFilter {
    pub fn is_empty(&self) -> bool {
        self.search.is_none() && self.q.is_none()
    }
}

pub fn page(first: Option<i64>, max: Option<i64>) -> (usize, usize) {
    let max = max.filter(|max| *max > 0).unwrap_or(DEFAULT_MAX).min(LARGEST_MAX);
    let first = first.filter(|first| *first > 0).unwrap_or(0);

    (first as usize, max as usize)
}

/// Groups of any depth that match, flat, ordered by name.
pub async fn find(
    realm_id: &str,
    filter: &GroupFilter,
    first: Option<i64>,
    max: Option<i64>,
) -> laravel::Result<Result<Vec<KeycloakGroup>, String>> {
    let query = match build(realm_id, false, filter) {
        Ok(query) => query,
        Err(message) => return Ok(Err(message)),
    };
    let (first, max) = page(first, max);

    let groups = query
        .order_by("name")
        .order_by("id")
        .limit(max as u64)
        .offset(first as u64)
        .get::<KeycloakGroup>()
        .await?;

    Ok(Ok(groups))
}

pub async fn count(realm_id: &str, top: bool, search: Option<&str>) -> laravel::Result<Result<u64, String>> {
    let filter = GroupFilter {
        search: search.map(str::to_string),
        ..GroupFilter::default()
    };

    match build(realm_id, top, &filter) {
        Ok(query) => Ok(Ok(query.count().await?)),
        Err(message) => Ok(Err(message)),
    }
}

fn build(realm_id: &str, top: bool, filter: &GroupFilter) -> Result<db::Builder, String> {
    if [&filter.search, &filter.q]
        .into_iter()
        .flatten()
        .any(|text| text.contains('\0'))
    {
        return Err("Filter values cannot contain NUL.".to_string());
    }

    let mut query = db::table("keycloak_group").filter(col("realm_id").eq(realm_id));

    if top {
        query = query.filter(col("parent_group").eq(TOP_LEVEL));
    }

    if let Some(search) = &filter.search {
        query = if filter.exact {
            query.filter(col("name").eq(search.as_str()))
        } else {
            query.filter(col("name").contains(search.as_str()))
        };
    }

    if let Some(q) = &filter.q {
        if q.split_whitespace().count() > MOST_Q_PAIRS {
            return Err(format!("At most {MOST_Q_PAIRS} attribute pairs are allowed."));
        }

        for pair in q.split_whitespace() {
            let (name, value) = pair
                .split_once(':')
                .filter(|(name, _)| !name.is_empty())
                .ok_or_else(|| format!("Invalid attribute query: {pair}."))?;

            query = query.filter(db::exists(
                db::table("group_attribute")
                    .filter(col("group_attribute.group_id").eq(col("keycloak_group.id")))
                    .filter(col("name").eq(name))
                    .filter(col("value").eq(value)),
            ));
        }
    }

    Ok(query)
}
