use laravel::auth::Authenticate;
use laravel::prelude::*;

use crate::http::guards::AdminTokens;
use crate::http::handlers::{token, whoami};

pub fn routes(route: &mut Router) {
    route.post("/realms/{realm}/protocol/openid-connect/token", token::store);

    route
        .prefix("/admin")
        .middleware(Authenticate::via::<AdminTokens>())
        .group(|route| {
            route.get("/whoami", whoami::show);
        });
}
