use laravel::auth::Authenticate;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::guards::AdminTokens;
use crate::http::handlers::{
    authz_resource_links, authz_resource_search, authz_resources, authz_scope_links, authz_scope_search, authz_scopes,
    client_available_scopes, client_default_scopes, client_optional_scopes, client_protocol_mapper_batches,
    client_protocol_mappers, client_protocol_mappers_by_protocol, client_role_composites, client_role_holders,
    client_role_scope_mappings_of_client_scopes, client_role_scope_mappings_of_clients, client_roles, client_scopes,
    clients, group_children, group_client_role_mappings, group_realm_role_mappings, group_role_mappings, groups,
    identity_provider_mapper_types, identity_provider_mappers, identity_providers, realm_logout, realm_role_composites,
    realm_role_holders, realm_role_scope_mappings_of_client_scopes, realm_role_scope_mappings_of_clients, realm_roles,
    realm_sessions, realms, resource_server, role_composites_by_id, roles_by_id, scope_mappings_of_client_scopes,
    scope_mappings_of_clients, scope_protocol_mapper_batches, scope_protocol_mappers,
    scope_protocol_mappers_by_protocol, token, user_client_role_mappings, user_password, user_realm_role_mappings,
    user_role_mappings, user_unmanaged_attributes, users, whoami,
};

pub fn routes(route: &mut Router) {
    route
        .post("/realms/{realm}/protocol/openid-connect/token", token::store)
        .middleware(Throttle::per_minute(10).bucket("token"));

    route
        .prefix("/admin")
        .middleware(Authenticate::via::<AdminTokens>())
        .group(|route| {
            route.get("/whoami", whoami::show);
            route.get("/realms", realms::index);
            route.post("/realms", realms::store);
            route.get("/realms/{realm}", realms::show);
            route.put("/realms/{realm}", realms::update);
            route.delete("/realms/{realm}", realms::destroy);
            route.post("/realms/{realm}/logout-all", realm_logout::store);
            route.delete("/realms/{realm}/sessions/{session}", realm_sessions::destroy);
            route.get("/realms/{realm}/users", users::index);
            route.post("/realms/{realm}/users", users::store);
            route.get("/realms/{realm}/users/count", users::count);
            route.get("/realms/{realm}/groups", groups::index);
            route.post("/realms/{realm}/groups", groups::store);
            route.get("/realms/{realm}/groups/{group-id}/children", group_children::index);
            route.post("/realms/{realm}/groups/{group-id}/children", group_children::store);
            route.get("/realms/{realm}/groups/count", groups::count);
            route.get("/realms/{realm}/groups/{group-id}", groups::show);
            route.put("/realms/{realm}/groups/{group-id}", groups::update);
            route.delete("/realms/{realm}/groups/{group-id}", groups::destroy);
            route.get("/realms/{realm}/roles", realm_roles::index);
            route.post("/realms/{realm}/roles", realm_roles::store);
            route.get("/realms/{realm}/roles/{role-name}", realm_roles::show);
            route.get(
                "/realms/{realm}/roles/{role-name}/composites",
                realm_role_composites::index,
            );
            route.post(
                "/realms/{realm}/roles/{role-name}/composites",
                realm_role_composites::store,
            );
            route.delete(
                "/realms/{realm}/roles/{role-name}/composites",
                realm_role_composites::destroy,
            );
            route.get(
                "/realms/{realm}/roles/{role-name}/composites/realm",
                realm_role_composites::realm,
            );
            route.get(
                "/realms/{realm}/roles/{role-name}/composites/clients/{client-uuid}",
                realm_role_composites::clients,
            );
            route.get("/realms/{realm}/roles/{role-name}/users", realm_role_holders::users);
            route.get("/realms/{realm}/roles/{role-name}/groups", realm_role_holders::groups);
            route.put("/realms/{realm}/roles/{role-name}", realm_roles::update);
            route.delete("/realms/{realm}/roles/{role-name}", realm_roles::destroy);
            route.get("/realms/{realm}/roles-by-id/{role-id}", roles_by_id::show);
            route.get(
                "/realms/{realm}/roles-by-id/{role-id}/composites",
                role_composites_by_id::index,
            );
            route.post(
                "/realms/{realm}/roles-by-id/{role-id}/composites",
                role_composites_by_id::store,
            );
            route.delete(
                "/realms/{realm}/roles-by-id/{role-id}/composites",
                role_composites_by_id::destroy,
            );
            route.get(
                "/realms/{realm}/roles-by-id/{role-id}/composites/realm",
                role_composites_by_id::realm,
            );
            route.get(
                "/realms/{realm}/roles-by-id/{role-id}/composites/clients/{client-uuid}",
                role_composites_by_id::clients,
            );
            route.put("/realms/{realm}/roles-by-id/{role-id}", roles_by_id::update);
            route.delete("/realms/{realm}/roles-by-id/{role-id}", roles_by_id::destroy);
            route.get("/realms/{realm}/clients", clients::index);
            route.post("/realms/{realm}/clients", clients::store);
            route.get(
                "/realms/{realm}/clients/{client-uuid}/roles/{role-name}/composites",
                client_role_composites::index,
            );
            route.post(
                "/realms/{realm}/clients/{client-uuid}/roles/{role-name}/composites",
                client_role_composites::store,
            );
            route.delete(
                "/realms/{realm}/clients/{client-uuid}/roles/{role-name}/composites",
                client_role_composites::destroy,
            );
            route.get(
                "/realms/{realm}/clients/{client-uuid}/roles/{role-name}/composites/realm",
                client_role_composites::realm,
            );
            route.get(
                "/realms/{realm}/clients/{client-uuid}/roles/{role-name}/composites/clients/{target-client-uuid}",
                client_role_composites::clients,
            );
            route.get(
                "/realms/{realm}/clients/{client-uuid}/roles/{role-name}/users",
                client_role_holders::users,
            );
            route.get(
                "/realms/{realm}/clients/{client-uuid}/roles/{role-name}/groups",
                client_role_holders::groups,
            );
            route.get("/realms/{realm}/clients/{client-uuid}/roles", client_roles::index);
            route.post("/realms/{realm}/clients/{client-uuid}/roles", client_roles::store);
            route.get(
                "/realms/{realm}/clients/{client-uuid}/roles/{role-name}",
                client_roles::show,
            );
            route.put(
                "/realms/{realm}/clients/{client-uuid}/roles/{role-name}",
                client_roles::update,
            );
            route.delete(
                "/realms/{realm}/clients/{client-uuid}/roles/{role-name}",
                client_roles::destroy,
            );
            route.get("/realms/{realm}/clients/{client-uuid}", clients::show);
            route.put("/realms/{realm}/clients/{client-uuid}", clients::update);
            route.delete("/realms/{realm}/clients/{client-uuid}", clients::destroy);
            route.get(
                "/realms/{realm}/groups/{group-id}/role-mappings",
                group_role_mappings::index,
            );
            route.get(
                "/realms/{realm}/groups/{group-id}/role-mappings/realm",
                group_realm_role_mappings::index,
            );
            route.post(
                "/realms/{realm}/groups/{group-id}/role-mappings/realm",
                group_realm_role_mappings::store,
            );
            route.delete(
                "/realms/{realm}/groups/{group-id}/role-mappings/realm",
                group_realm_role_mappings::destroy,
            );
            route.get(
                "/realms/{realm}/groups/{group-id}/role-mappings/realm/available",
                group_realm_role_mappings::available,
            );
            route.get(
                "/realms/{realm}/groups/{group-id}/role-mappings/realm/composite",
                group_realm_role_mappings::composite,
            );
            route.get(
                "/realms/{realm}/groups/{group-id}/role-mappings/clients/{client-id}",
                group_client_role_mappings::index,
            );
            route.post(
                "/realms/{realm}/groups/{group-id}/role-mappings/clients/{client-id}",
                group_client_role_mappings::store,
            );
            route.delete(
                "/realms/{realm}/groups/{group-id}/role-mappings/clients/{client-id}",
                group_client_role_mappings::destroy,
            );
            route.get(
                "/realms/{realm}/groups/{group-id}/role-mappings/clients/{client-id}/available",
                group_client_role_mappings::available,
            );
            route.get(
                "/realms/{realm}/groups/{group-id}/role-mappings/clients/{client-id}/composite",
                group_client_role_mappings::composite,
            );
            route.get("/realms/{realm}/client-scopes", client_scopes::index);
            route.post("/realms/{realm}/client-scopes", client_scopes::store);
            route.get("/realms/{realm}/client-scopes/{client-scope-id}", client_scopes::show);
            route.put("/realms/{realm}/client-scopes/{client-scope-id}", client_scopes::update);
            route.delete(
                "/realms/{realm}/client-scopes/{client-scope-id}",
                client_scopes::destroy,
            );
            route.get("/realms/{realm}/client-templates", client_scopes::index);
            route.post("/realms/{realm}/client-templates", client_scopes::store);
            route.get(
                "/realms/{realm}/client-templates/{client-scope-id}",
                client_scopes::show,
            );
            route.put(
                "/realms/{realm}/client-templates/{client-scope-id}",
                client_scopes::update,
            );
            route.delete(
                "/realms/{realm}/client-templates/{client-scope-id}",
                client_scopes::destroy,
            );
            route.get(
                "/realms/{realm}/clients/{client-uuid}/protocol-mappers/models",
                client_protocol_mappers::index,
            );
            route.get(
                "/realms/{realm}/clients/{client-uuid}/protocol-mappers/models/{id}",
                client_protocol_mappers::show,
            );
            route.get(
                "/realms/{realm}/clients/{client-uuid}/protocol-mappers/protocol/{protocol}",
                client_protocol_mappers_by_protocol::index,
            );
            route.get(
                "/realms/{realm}/client-scopes/{client-scope-id}/protocol-mappers/models",
                scope_protocol_mappers::index,
            );
            route.get(
                "/realms/{realm}/client-scopes/{client-scope-id}/protocol-mappers/models/{id}",
                scope_protocol_mappers::show,
            );
            route.get(
                "/realms/{realm}/client-scopes/{client-scope-id}/protocol-mappers/protocol/{protocol}",
                scope_protocol_mappers_by_protocol::index,
            );
            route.get(
                "/realms/{realm}/client-templates/{client-scope-id}/protocol-mappers/models",
                scope_protocol_mappers::index,
            );
            route.get(
                "/realms/{realm}/client-templates/{client-scope-id}/protocol-mappers/models/{id}",
                scope_protocol_mappers::show,
            );
            route.get(
                "/realms/{realm}/client-templates/{client-scope-id}/protocol-mappers/protocol/{protocol}",
                scope_protocol_mappers_by_protocol::index,
            );
            route.post(
                "/realms/{realm}/clients/{client-uuid}/protocol-mappers/models",
                client_protocol_mappers::store,
            );
            route.post(
                "/realms/{realm}/clients/{client-uuid}/protocol-mappers/add-models",
                client_protocol_mapper_batches::store,
            );
            route.post(
                "/realms/{realm}/client-scopes/{client-scope-id}/protocol-mappers/models",
                scope_protocol_mappers::store,
            );
            route.post(
                "/realms/{realm}/client-scopes/{client-scope-id}/protocol-mappers/add-models",
                scope_protocol_mapper_batches::store,
            );
            route.post(
                "/realms/{realm}/client-templates/{client-scope-id}/protocol-mappers/models",
                scope_protocol_mappers::store,
            );
            route.post(
                "/realms/{realm}/client-templates/{client-scope-id}/protocol-mappers/add-models",
                scope_protocol_mapper_batches::store,
            );
            route.put(
                "/realms/{realm}/clients/{client-uuid}/protocol-mappers/models/{id}",
                client_protocol_mappers::update,
            );
            route.delete(
                "/realms/{realm}/clients/{client-uuid}/protocol-mappers/models/{id}",
                client_protocol_mappers::destroy,
            );
            route.put(
                "/realms/{realm}/client-scopes/{client-scope-id}/protocol-mappers/models/{id}",
                scope_protocol_mappers::update,
            );
            route.delete(
                "/realms/{realm}/client-scopes/{client-scope-id}/protocol-mappers/models/{id}",
                scope_protocol_mappers::destroy,
            );
            route.put(
                "/realms/{realm}/client-templates/{client-scope-id}/protocol-mappers/models/{id}",
                scope_protocol_mappers::update,
            );
            route.delete(
                "/realms/{realm}/client-templates/{client-scope-id}/protocol-mappers/models/{id}",
                scope_protocol_mappers::destroy,
            );
            route.get(
                "/realms/{realm}/clients/{client-uuid}/scope-mappings",
                scope_mappings_of_clients::index,
            );
            route.get(
                "/realms/{realm}/clients/{client-uuid}/scope-mappings/realm",
                realm_role_scope_mappings_of_clients::index,
            );
            route.get(
                "/realms/{realm}/clients/{client-uuid}/scope-mappings/realm/available",
                realm_role_scope_mappings_of_clients::available,
            );
            route.get(
                "/realms/{realm}/clients/{client-uuid}/scope-mappings/realm/composite",
                realm_role_scope_mappings_of_clients::composite,
            );
            route.get(
                "/realms/{realm}/clients/{client-uuid}/scope-mappings/clients/{client}",
                client_role_scope_mappings_of_clients::index,
            );
            route.get(
                "/realms/{realm}/clients/{client-uuid}/scope-mappings/clients/{client}/available",
                client_role_scope_mappings_of_clients::available,
            );
            route.get(
                "/realms/{realm}/clients/{client-uuid}/scope-mappings/clients/{client}/composite",
                client_role_scope_mappings_of_clients::composite,
            );
            route.get(
                "/realms/{realm}/client-scopes/{client-scope-id}/scope-mappings",
                scope_mappings_of_client_scopes::index,
            );
            route.get(
                "/realms/{realm}/client-scopes/{client-scope-id}/scope-mappings/realm",
                realm_role_scope_mappings_of_client_scopes::index,
            );
            route.get(
                "/realms/{realm}/client-scopes/{client-scope-id}/scope-mappings/realm/available",
                realm_role_scope_mappings_of_client_scopes::available,
            );
            route.get(
                "/realms/{realm}/client-scopes/{client-scope-id}/scope-mappings/realm/composite",
                realm_role_scope_mappings_of_client_scopes::composite,
            );
            route.get(
                "/realms/{realm}/client-scopes/{client-scope-id}/scope-mappings/clients/{client}",
                client_role_scope_mappings_of_client_scopes::index,
            );
            route.get(
                "/realms/{realm}/client-scopes/{client-scope-id}/scope-mappings/clients/{client}/available",
                client_role_scope_mappings_of_client_scopes::available,
            );
            route.get(
                "/realms/{realm}/client-scopes/{client-scope-id}/scope-mappings/clients/{client}/composite",
                client_role_scope_mappings_of_client_scopes::composite,
            );
            route.get(
                "/realms/{realm}/client-templates/{client-scope-id}/scope-mappings",
                scope_mappings_of_client_scopes::index,
            );
            route.get(
                "/realms/{realm}/client-templates/{client-scope-id}/scope-mappings/realm",
                realm_role_scope_mappings_of_client_scopes::index,
            );
            route.get(
                "/realms/{realm}/client-templates/{client-scope-id}/scope-mappings/realm/available",
                realm_role_scope_mappings_of_client_scopes::available,
            );
            route.get(
                "/realms/{realm}/client-templates/{client-scope-id}/scope-mappings/realm/composite",
                realm_role_scope_mappings_of_client_scopes::composite,
            );
            route.get(
                "/realms/{realm}/client-templates/{client-scope-id}/scope-mappings/clients/{client}",
                client_role_scope_mappings_of_client_scopes::index,
            );
            route.get(
                "/realms/{realm}/client-templates/{client-scope-id}/scope-mappings/clients/{client}/available",
                client_role_scope_mappings_of_client_scopes::available,
            );
            route.get(
                "/realms/{realm}/client-templates/{client-scope-id}/scope-mappings/clients/{client}/composite",
                client_role_scope_mappings_of_client_scopes::composite,
            );
            route.post(
                "/realms/{realm}/clients/{client-uuid}/scope-mappings/realm",
                realm_role_scope_mappings_of_clients::store,
            );
            route.delete(
                "/realms/{realm}/clients/{client-uuid}/scope-mappings/realm",
                realm_role_scope_mappings_of_clients::destroy,
            );
            route.post(
                "/realms/{realm}/client-scopes/{client-scope-id}/scope-mappings/realm",
                realm_role_scope_mappings_of_client_scopes::store,
            );
            route.delete(
                "/realms/{realm}/client-scopes/{client-scope-id}/scope-mappings/realm",
                realm_role_scope_mappings_of_client_scopes::destroy,
            );
            route.post(
                "/realms/{realm}/client-templates/{client-scope-id}/scope-mappings/realm",
                realm_role_scope_mappings_of_client_scopes::store,
            );
            route.delete(
                "/realms/{realm}/client-templates/{client-scope-id}/scope-mappings/realm",
                realm_role_scope_mappings_of_client_scopes::destroy,
            );
            route.post(
                "/realms/{realm}/clients/{client-uuid}/scope-mappings/clients/{client}",
                client_role_scope_mappings_of_clients::store,
            );
            route.delete(
                "/realms/{realm}/clients/{client-uuid}/scope-mappings/clients/{client}",
                client_role_scope_mappings_of_clients::destroy,
            );
            route.post(
                "/realms/{realm}/client-scopes/{client-scope-id}/scope-mappings/clients/{client}",
                client_role_scope_mappings_of_client_scopes::store,
            );
            route.delete(
                "/realms/{realm}/client-scopes/{client-scope-id}/scope-mappings/clients/{client}",
                client_role_scope_mappings_of_client_scopes::destroy,
            );
            route.post(
                "/realms/{realm}/client-templates/{client-scope-id}/scope-mappings/clients/{client}",
                client_role_scope_mappings_of_client_scopes::store,
            );
            route.delete(
                "/realms/{realm}/client-templates/{client-scope-id}/scope-mappings/clients/{client}",
                client_role_scope_mappings_of_client_scopes::destroy,
            );
            route.get(
                "/realms/{realm}/clients/{client-uuid}/available-client-scopes",
                client_available_scopes::index,
            );
            route.get(
                "/realms/{realm}/clients/{client-uuid}/default-client-scopes",
                client_default_scopes::index,
            );
            route.get(
                "/realms/{realm}/clients/{client-uuid}/optional-client-scopes",
                client_optional_scopes::index,
            );
            route.put(
                "/realms/{realm}/clients/{client-uuid}/default-client-scopes/{clientScopeId}",
                client_default_scopes::update,
            );
            route.delete(
                "/realms/{realm}/clients/{client-uuid}/default-client-scopes/{clientScopeId}",
                client_default_scopes::destroy,
            );
            route.put(
                "/realms/{realm}/clients/{client-uuid}/optional-client-scopes/{clientScopeId}",
                client_optional_scopes::update,
            );
            route.delete(
                "/realms/{realm}/clients/{client-uuid}/optional-client-scopes/{clientScopeId}",
                client_optional_scopes::destroy,
            );
            route.get("/realms/{realm}/identity-provider/instances", identity_providers::index);
            route.get(
                "/realms/{realm}/identity-provider/instances/{alias}",
                identity_providers::show,
            );
            route.post("/realms/{realm}/identity-provider/instances", identity_providers::store);
            route.put(
                "/realms/{realm}/identity-provider/instances/{alias}",
                identity_providers::update,
            );
            route.delete(
                "/realms/{realm}/identity-provider/instances/{alias}",
                identity_providers::destroy,
            );
            route.get(
                "/realms/{realm}/identity-provider/instances/{alias}/mapper-types",
                identity_provider_mapper_types::index,
            );
            route.get(
                "/realms/{realm}/identity-provider/instances/{alias}/mappers",
                identity_provider_mappers::index,
            );
            route.post(
                "/realms/{realm}/identity-provider/instances/{alias}/mappers",
                identity_provider_mappers::store,
            );
            route.get(
                "/realms/{realm}/identity-provider/instances/{alias}/mappers/{id}",
                identity_provider_mappers::show,
            );
            route.put(
                "/realms/{realm}/identity-provider/instances/{alias}/mappers/{id}",
                identity_provider_mappers::update,
            );
            route.delete(
                "/realms/{realm}/identity-provider/instances/{alias}/mappers/{id}",
                identity_provider_mappers::destroy,
            );
            route.get(
                "/realms/{realm}/clients/{client-uuid}/authz/resource-server",
                resource_server::show,
            );
            route.put(
                "/realms/{realm}/clients/{client-uuid}/authz/resource-server",
                resource_server::update,
            );
            route.get(
                "/realms/{realm}/clients/{client-uuid}/authz/resource-server/scope",
                authz_scopes::index,
            );
            route.get(
                "/realms/{realm}/clients/{client-uuid}/authz/resource-server/scope/search",
                authz_scope_search::index,
            );
            route.get(
                "/realms/{realm}/clients/{client-uuid}/authz/resource-server/scope/{scope-id}",
                authz_scopes::show,
            );
            route.get(
                "/realms/{realm}/clients/{client-uuid}/authz/resource-server/scope/{scope-id}/resources",
                authz_scope_links::resources,
            );
            route.get(
                "/realms/{realm}/clients/{client-uuid}/authz/resource-server/scope/{scope-id}/permissions",
                authz_scope_links::permissions,
            );
            route.post(
                "/realms/{realm}/clients/{client-uuid}/authz/resource-server/scope",
                authz_scopes::store,
            );
            route.put(
                "/realms/{realm}/clients/{client-uuid}/authz/resource-server/scope/{scope-id}",
                authz_scopes::update,
            );
            route.delete(
                "/realms/{realm}/clients/{client-uuid}/authz/resource-server/scope/{scope-id}",
                authz_scopes::destroy,
            );
            route.get(
                "/realms/{realm}/clients/{client-uuid}/authz/resource-server/resource",
                authz_resources::index,
            );
            route.get(
                "/realms/{realm}/clients/{client-uuid}/authz/resource-server/resource/search",
                authz_resource_search::index,
            );
            route.get(
                "/realms/{realm}/clients/{client-uuid}/authz/resource-server/resource/{resource-id}",
                authz_resources::show,
            );
            route.get(
                "/realms/{realm}/clients/{client-uuid}/authz/resource-server/resource/{resource-id}/attributes",
                authz_resource_links::attributes,
            );
            route.get(
                "/realms/{realm}/clients/{client-uuid}/authz/resource-server/resource/{resource-id}/permissions",
                authz_resource_links::permissions,
            );
            route.get(
                "/realms/{realm}/clients/{client-uuid}/authz/resource-server/resource/{resource-id}/scopes",
                authz_resource_links::scopes,
            );
            route.post(
                "/realms/{realm}/clients/{client-uuid}/authz/resource-server/resource",
                authz_resources::store,
            );
            route.put(
                "/realms/{realm}/clients/{client-uuid}/authz/resource-server/resource/{resource-id}",
                authz_resources::update,
            );
            route.delete(
                "/realms/{realm}/clients/{client-uuid}/authz/resource-server/resource/{resource-id}",
                authz_resources::destroy,
            );
            route.get("/realms/{realm}/users/{user-id}", users::show);
            route.put("/realms/{realm}/users/{user-id}", users::update);
            route.delete("/realms/{realm}/users/{user-id}", users::destroy);
            route.put("/realms/{realm}/users/{user-id}/reset-password", user_password::update);
            route.get(
                "/realms/{realm}/users/{user-id}/role-mappings",
                user_role_mappings::index,
            );
            route.get(
                "/realms/{realm}/users/{user-id}/role-mappings/realm",
                user_realm_role_mappings::index,
            );
            route.get(
                "/realms/{realm}/users/{user-id}/role-mappings/realm/available",
                user_realm_role_mappings::available,
            );
            route.get(
                "/realms/{realm}/users/{user-id}/role-mappings/realm/composite",
                user_realm_role_mappings::composite,
            );
            route.get(
                "/realms/{realm}/users/{user-id}/role-mappings/clients/{client-id}",
                user_client_role_mappings::index,
            );
            route.post(
                "/realms/{realm}/users/{user-id}/role-mappings/clients/{client-id}",
                user_client_role_mappings::store,
            );
            route.delete(
                "/realms/{realm}/users/{user-id}/role-mappings/clients/{client-id}",
                user_client_role_mappings::destroy,
            );
            route.get(
                "/realms/{realm}/users/{user-id}/role-mappings/clients/{client-id}/available",
                user_client_role_mappings::available,
            );
            route.get(
                "/realms/{realm}/users/{user-id}/role-mappings/clients/{client-id}/composite",
                user_client_role_mappings::composite,
            );
            route.post(
                "/realms/{realm}/users/{user-id}/role-mappings/realm",
                user_realm_role_mappings::store,
            );
            route.delete(
                "/realms/{realm}/users/{user-id}/role-mappings/realm",
                user_realm_role_mappings::destroy,
            );
            route.get(
                "/realms/{realm}/users/{user-id}/unmanagedAttributes",
                user_unmanaged_attributes::show,
            );
        });
}
