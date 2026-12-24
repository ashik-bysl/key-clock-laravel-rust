# Authz Slice A: Resource Server and Scopes Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Let a client have a resource server (authorization services), read and change its settings, and manage its authorization scopes.

**Architecture:** An action layer in `src/actions/authz/` (`mod.rs`, `resource_server.rs` for the row, its representation and the enable/disable rules, `scopes.rs` for scope JSON, validation and writes, `links.rs` for the brief resource and permission JSON that scope link reads need and slices B and C reuse) and handler modules `resource_server` (`show`, `update`), `authz_scopes` (`index`, `show`, `store`, `update`, `destroy`), `authz_scope_search` (`index`, the odd route) and `authz_scope_links` (`resources`, `permissions`, the odd routes). The clients slice gains the `authorizationServicesEnabled` flag. Same patterns as slices 2 to 12 (`admin_error`, `lock_realm`, re-read inside the lock).

**Tech Stack:** Laravel for Rust 0.4 (Postgres), `serde_json`. No new crates.

**Spec:** `openspec/specs/resource-server/spec.md` and `openspec/specs/authz-scopes/spec.md`. Conventions: `docs/superpowers/plans/2026-12-24-identity-providers-admin-api.md`.

## Scope

In (10 routes, plus the client flag):
- `GET|PUT /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server`
- `GET|POST /.../authz/resource-server/scope`, `GET /.../scope/search`, `GET|PUT|DELETE /.../scope/{scope-id}`, `GET /.../scope/{scope-id}/resources`, `GET /.../scope/{scope-id}/permissions`
- The `authorizationServicesEnabled` flag on `POST /clients` and `PUT /clients/{id}` and in the client representation.

Out of this slice: resources (slice B), policies, permissions and `settings` (slice C). Out of Authz for good, recorded in the specs as not built: `POST .../resource-server/import`, `POST .../policy/evaluate`, `POST .../permission/evaluate` (they need a bulk importer and a policy engine).

## Global Constraints

- Rules from slices 2 to 12 hold: `{realm}` is the realm name; errors are `{"errorMessage": "..."}` through `admin_error`; unknown realm 404 `Realm not found.`; unknown client (or one of another realm, NUL, oversized) 404 `Client not found.`; a client with no resource server 404 `Resource server not found.`; a scope that is not in that resource server (another client's scope, NUL, oversized) 404 `Authorization scope not found.`; never 500; every ordered or paged query ends with `id`. Tests run with `DATABASE_URL=postgres://postgres:secret@127.0.0.1/laravel cargo test`.
- Storage: `resource_server(id, allow_rs_remote_mgmt, policy_enforce_mode, decision_strategy)` where `id` is the client's uuid (a logical reference to `client.id`; client delete already purges it); `resource_server_scope(id, name, icon_uri, resource_server_id, display_name)` unique `(name, resource_server_id)`; links `resource_scope(resource_id, scope_id)` and `scope_policy(scope_id, policy_id)`; resources in `resource_server_resource` and their URIs in `resource_uris`; policies in `resource_server_policy`.
- A resource server exists exactly when its row exists. `authorizationServicesEnabled` in the client representation is that fact (one `exists` query per client).
- Enabling: `POST /clients` or `PUT /clients/{id}` with `authorizationServicesEnabled: true` inserts the row (id = client uuid, `allow_rs_remote_mgmt` false, `policy_enforce_mode` 0, `decision_strategy` 1) when missing, and is a no-op when present. `false` removes the resource server with everything under it through `purge("resource_server", "id", client_id)`. The value must be a boolean (400 otherwise, through `FLAG_FIELDS`). `true` for a client that is, after the update, public or bearer-only is 400 `Authorization services need a confidential client.` and changes nothing. A PUT that makes an enabled client public or bearer-only is the same 400. The flag change runs under `lock_realm` and in the client's own transaction. Service accounts are not enabled by this.
- Enum storage: `policyEnforcementMode` ENFORCING 0, PERMISSIVE 1, DISABLED 2; `decisionStrategy` AFFIRMATIVE 0, UNANIMOUS 1, CONSENSUS 2. A stored number outside these renders as ENFORCING and UNANIMOUS.
- Resource server representation: `{id, clientId, name, allowRemoteResourceManagement, policyEnforcementMode, decisionStrategy}` with `id` the client uuid and `clientId` and `name` the client's `clientId`; no lists. `PUT` takes the same fields: only the last three are read, a missing one keeps its stored value, a wrong type or unknown enum text is 400, other fields are ignored; 204.
- Scope representation: `{id, name, iconUri, displayName}`, null fields left out. `name` required, 1 to 255 characters without NUL; `iconUri` and `displayName` null or text of at most 255 characters without NUL. A name used in the same resource server is 409 `Authorization scope already exists.`; the same name in another resource server is fine.
- `GET .../scope`: filters `name` (case-insensitive substring) and `scopeId` (exact id); `first` and `max` through `groups::search::page` (default 100, at most 1000, bad values fall back); ordered `name, id`; a NUL in a filter is 400. `GET .../scope/search?name=` returns the scope with exactly that name, 204 and no body when none, 400 when `name` is missing or empty.
- `POST .../scope`: 201 with the created scope as the body (Keycloak; the spec said 200 and is amended). `PUT .../scope/{id}`: replaces name, iconUri and displayName (a field left out is cleared), a body `id` is ignored, 204 (the spec said 200). `DELETE .../scope/{id}`: 204 (the spec said 200); removes its `resource_scope` and `scope_policy` rows and the scope; resources and policies stay.
- `GET .../scope/{id}/resources`: resources that have the scope, ordered `name, id`, each `{_id, name, type, icon_uri, displayName, ownerManagedAccess, owner: {id}, uris}` with null fields and an empty `uris` left out. `GET .../scope/{id}/permissions`: policies of type `resource` or `scope` linked through `scope_policy`, ordered `name, id`, each `{id, name, description, type, logic, decisionStrategy}` (`logic` POSITIVE 0 or NEGATIVE 1, `decisionStrategy` as above, null left out). These two JSON shapes live in `links.rs` for slices B and C to reuse.
- Writes (`PUT` resource server, scope `POST`, `PUT`, `DELETE`, and the client flag change) run in `db::transaction` after `lock_realm(realm_id)` (404 `Realm not found.` when it reports the realm gone), re-reading the client, the resource server and the scope inside the lock. Checks come before the first write.
- Rust style, handlers and tests follow `AGENTS.md`: one resource per handler module, standard verbs.

## Review Focus

- A client of another realm, a client with no resource server, a scope id of another client's resource server, `%00`, a 4000-character id: 404 and nothing changes, on every route. Test: `foreign_clients_servers_and_scopes_are_404`.
- The client flag: enabling creates the row once, repeating is a no-op, disabling removes the server with its scopes and links, a public or bearer-only client is refused, a client delete clears everything, the flag shows in the client representation. Test: `authorization_services_follow_the_client_flag`.
- Scope names are unique per resource server and not across servers; a rename onto a used name is 409 with nothing changed. Test: `scope_names_are_unique_per_resource_server`.
- Deleting a scope removes only its own links and leaves resources and policies, and the two link reads show exactly the linked ones. Test: `deleting_a_scope_detaches_it_and_keeps_resources_and_policies`.
- Hostile input: non-object bodies, 256-character names, NUL, non-string `iconUri`, unknown enum text, wrong types, `max=0`, missing `name` on search: 400 or defaults, never 500. Test: `invalid_scopes_and_settings_are_400`.

---

### Task 1: The flag and the resource server

**Files:** Create `src/actions/authz/{mod,resource_server}.rs`, `src/http/handlers/resource_server.rs`, `tests/authz_resource_server.rs`. Modify `src/actions/mod.rs`, `src/actions/clients/{lifecycle,representation}.rs`, `src/http/handlers/mod.rs`, `src/routes/keycloak.rs`, `tests/clients.rs` only if the flag list length is asserted there.
**Interfaces:**
- Produces `resource_server::{server_of(client_id) -> Result<Option<ResourceServer>>, enable(client_id), disable(client_id), server_json(&Client, &ResourceServer) -> Value, parse_settings(&Value) -> Result<Settings, String>}`; `FLAG_FIELDS` gains `authorizationServicesEnabled`; handlers `resource_server::{show, update}`; every later task's handlers resolve the realm, the client through `clients::lookup::client_in_realm` and the server through `server_of`.
- [ ] **Step 1: Write failing tests**: `authz_routes_require_a_token`, `authorization_services_follow_the_client_flag`, `an_admin_reads_and_updates_the_resource_server` (defaults, each enum, partial PUT keeps the rest, ignored fields), and the resource-server half of `foreign_clients_servers_and_scopes_are_404` and `invalid_scopes_and_settings_are_400` (bad enum, wrong types, non-object, public client, bearer-only, non-boolean flag).
- [ ] **Step 2:** Run `cargo test --test authz_resource_server`. Expected: new tests FAIL.
- [ ] **Step 3:** Implement the flag in `create_client` and `update_client` (under `lock_realm`, in their transaction, checking public and bearer-only on the effective values before any write), the representation, the two handlers and routes.
- [ ] **Step 4:** Run `cargo test --test authz_resource_server --test clients`. Expected: PASS.
- [ ] **Step 5:** Commit `src tests` with message "authorization services of a client".

### Task 2: Read scopes

**Files:** Create `src/actions/authz/{scopes,links}.rs`, `src/http/handlers/{authz_scopes,authz_scope_search,authz_scope_links}.rs`. Modify `mod.rs` files, routes, tests.
**Interfaces:**
- Consumes: Task 1 lookups.
- Produces `scopes::{scope_in_server(server_id, scope_id) -> Result<Option<ResourceServerScope>>, scope_json(&ResourceServerScope) -> Value, find(server_id, name, scope_id, first, max) -> Result<Result<Vec<ResourceServerScope>, String>>}`, `links::{resources_json(&[ResourceServerResource]) -> Result<Vec<Value>>, permissions_json(&[ResourceServerPolicy]) -> Vec<Value>}`; handlers `authz_scopes::{index, show}`, `authz_scope_search::index`, `authz_scope_links::{resources, permissions}`.
- [ ] **Step 1: Write failing tests**: `an_admin_lists_authorization_scopes` (order, `name`, `scopeId`, paging, bad paging, an empty list, another server's scopes left out, NUL filter 400), `an_admin_gets_and_searches_scopes` (get, search 200, 204, 400), `scope_links_show_the_linked_resources_and_permissions` (fixture rows linked through `resource_scope` and `scope_policy`; a policy of another type and another scope's rows left out; `uris`), and the scope half of `foreign_clients_servers_and_scopes_are_404`.
- [ ] **Step 2:** Run. Expected: new tests FAIL.
- [ ] **Step 3:** Implement with one query for the page and one chunked query for each link read; routes.
- [ ] **Step 4:** Run `cargo test --test authz_resource_server`. Expected: PASS.
- [ ] **Step 5:** Commit `src tests` with message "read authorization scopes".

### Task 3: Write scopes

**Files:** Modify `src/actions/authz/scopes.rs`, `src/http/handlers/authz_scopes.rs`, routes, tests.
**Interfaces:**
- Consumes: Task 2 lookups and JSON.
- Produces `scopes::validate_scope(&Value) -> Result<ScopeInput, String>`, `scopes::ScopeOutcome { Saved(ResourceServerScope), NameUsed, NotFound }`, `scopes::{create_scope, update_scope, delete_scope}`; handlers `authz_scopes::{store, update, destroy}`.
- [ ] **Step 1: Write failing tests**: `an_admin_manages_authorization_scopes` (201 with the body, 204 on update with a cleared field, 204 on delete), `scope_names_are_unique_per_resource_server`, `deleting_a_scope_detaches_it_and_keeps_resources_and_policies`, the write half of `foreign_clients_servers_and_scopes_are_404` and `invalid_scopes_and_settings_are_400`, and 401 on every write.
- [ ] **Step 2:** Run. Expected: new tests FAIL.
- [ ] **Step 3:** Implement: validate before the lock, then transaction, `lock_realm`, re-read the server and the scope, name check before any write; delete removes the two link tables first.
- [ ] **Step 4:** Run `cargo test --test authz_resource_server`. Expected: PASS.
- [ ] **Step 5:** Commit `src tests` with message "write authorization scopes".

### Task 4: Whole-slice checks

- [ ] **Step 1:** `cargo fmt`, then `cargo clippy --all-targets`. Expected: no warnings.
- [ ] **Step 2:** `DATABASE_URL=postgres://postgres:secret@127.0.0.1/laravel cargo test`. Expected: all pass.
- [ ] **Step 3:** Amend `openspec/specs/resource-server/spec.md`, `authz-scopes/spec.md` and `clients/spec.md` for the rulings (404 messages, the flag and its rules, enums, PUT 204, scope create 201 with body, update and delete 204, filters and defaults, link shapes) and mark `import` as not built with the reason; add a line to the other Authz specs naming the two `evaluate` routes as not built. Run `npx openspec validate --specs --no-interactive`. Expected: 58 passed.
- [ ] **Step 4:** `cargo run -- route:list`. Expected: 10 routes under `/authz/resource-server` for this slice (2 server and 8 scope).
- [ ] **Step 5:** Commit any formatting or spec change with message "format and specs".
