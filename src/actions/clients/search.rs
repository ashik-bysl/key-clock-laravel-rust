use laravel::db::{self, col};

use crate::models::Client;

const DEFAULT_MAX: i64 = 100;
const LARGEST_MAX: i64 = 1000;

#[derive(Default)]
pub struct ClientFilter {
    pub client_id: Option<String>,
    pub search: bool,
    pub q: Option<String>,
}

pub async fn find(
    realm_id: &str,
    filter: &ClientFilter,
    first: Option<i64>,
    max: Option<i64>,
) -> laravel::Result<Result<Vec<Client>, String>> {
    let query = match build(realm_id, filter) {
        Ok(query) => query,
        Err(message) => return Ok(Err(message)),
    };
    let max = max.filter(|max| *max > 0).unwrap_or(DEFAULT_MAX).min(LARGEST_MAX);
    let first = first.filter(|first| *first > 0).unwrap_or(0);

    let clients = query
        .order_by("client_id")
        .limit(max as u64)
        .offset(first as u64)
        .get::<Client>()
        .await?;

    Ok(Ok(clients))
}

fn build(realm_id: &str, filter: &ClientFilter) -> Result<db::Builder, String> {
    let texts = [&filter.client_id, &filter.q];

    if texts.into_iter().flatten().any(|text| text.contains('\0')) {
        return Err("Filter values cannot contain NUL.".to_string());
    }

    let mut query = db::table("client").filter(col("realm_id").eq(realm_id));

    if let Some(client_id) = &filter.client_id {
        query = if filter.search {
            query.filter(col("client_id").contains(client_id.as_str()))
        } else {
            query.filter(col("client_id").eq(client_id.as_str()))
        };
    }

    if let Some(q) = &filter.q {
        for pair in q.split_whitespace() {
            let (name, value) = pair
                .split_once(':')
                .filter(|(name, _)| !name.is_empty())
                .ok_or_else(|| format!("Invalid attribute query: {pair}."))?;

            query = query.filter(db::exists(
                db::table("client_attributes")
                    .filter(col("client_attributes.client_id").eq(col("client.id")))
                    .filter(col("name").eq(name))
                    .filter(col("value").eq(value)),
            ));
        }
    }

    Ok(query)
}
