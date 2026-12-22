use laravel::prelude::*;

use crate::http::handlers::token;

pub fn routes(route: &mut Router) {
    route.post("/realms/{realm}/protocol/openid-connect/token", token::store);
}
