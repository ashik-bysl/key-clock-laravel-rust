# Clients Admin API Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The five core `clients` operations (list, create, get, update, delete) so an admin can register the clients that users log in through.

**Architecture:** Thin handlers in `src/http/handlers/clients.rs`. Logic in `src/actions/clients/` (`lookup.rs`: client in realm; `representation.rs`: JSON ↔ `client` + `client_attributes` + `redirect_uris` + `web_origins`, validation; `search.rs`: list filters; `lifecycle.rs`: create, update, delete). Same patterns as slices 2 and 3 (`src/actions/realms/`, `src/actions/users/`), including the raw-body helper `http::admin_body::raw_json`.

**Tech Stack:** Laravel for Rust 0.4 (Postgres), `serde_json`. No new crates.

**Spec:** `openspec/specs/clients/spec.md` (requirements List, Create, Get, Update, Delete). Conventions: `docs/superpowers/plans/2026-12-22-users-admin-api.md`.

## Scope

In: `GET|POST /admin/realms/{realm}/clients`, `GET|PUT|DELETE /admin/realms/{realm}/clients/{client-uuid}`.

Out (later slices): `service-account-user`, `installation/providers/{providerId}`, `management/permissions` (clients spec); client secrets, certificates, roles, scope mappings, protocol mappers, sessions, default and optional scopes, initial access, registration policies. Writes ignore the nested keys that belong to them (`protocolMappers`, `defaultClientScopes`, `optionalClientScopes`, `authorizationSettings`, `access`, `authenticationFlowBindingOverrides`).

## Global Constraints

- Rules from slices 2 and 3 hold: `{realm}` is the realm name; errors are `{"errorMessage": "..."}` through `admin_error`; unknown realm 404 `Realm not found.`; values the database cannot hold (over 255 characters, NUL) give 400, never 500; request bodies are read with `raw_json` (no trimming, no blank-to-null); a NUL in a path segment or filter is 404 or 400, never 500. Tests run with `DATABASE_URL=postgres://postgres:secret@127.0.0.1/laravel cargo test`.
- `{client-uuid}` is the client's `id`. A client of another realm is 404 `Client not found.` on every route.
- Success codes: list 200, create 201 with `Location: {APP_URL}/admin/realms/{realm}/clients/{id}` (realm name percent-escaped with `escape_segment`) and empty body, get 200, update 204, delete 204.
- `clientId`: required on create, trimmed, 1 to 255 characters, no control characters, case-sensitive, unique per realm (`uk_b71cjlbenv945rb6gcon438at` on `(realm_id, client_id)`); a taken one gives 409 on create and update. Use `db::is_unique_violation` for the race.
- Representation keys and columns: `id`, `clientId`, `name`, `description`, `rootUrl`, `baseUrl`, `adminUrl` (`management_url`), `enabled`, `alwaysDisplayInConsole`, `clientAuthenticatorType`, `secret`, `redirectUris`, `webOrigins`, `notBefore`, `bearerOnly`, `consentRequired`, `standardFlowEnabled`, `implicitFlowEnabled`, `directAccessGrantsEnabled`, `serviceAccountsEnabled`, `publicClient`, `frontchannelLogout`, `protocol`, `fullScopeAllowed`, `nodeReRegistrationTimeout`, `surrogateAuthRequired`, `attributes` (object of string to string from `client_attributes`). Every other key is ignored on write and omitted on read. Text fields 255 characters; a blank string on update clears the field.
- Defaults on create: `enabled` true, `protocol` `openid-connect`, `publicClient` false, `fullScopeAllowed` true, `standardFlowEnabled` true, `clientAuthenticatorType` `client-secret`, all other flags false. Booleans must be JSON booleans, else 400.
- `redirectUris` and `webOrigins`: arrays of strings (each 1 to 255 characters, no duplicates kept); present on update replaces the set, absent leaves it. `attributes`: values are strings, numbers or booleans stored as strings; present on update replaces the whole map.
- Secret: a confidential client (`publicClient` false and `bearerOnly` false) gets a generated 32-character alphanumeric secret on create unless the body supplies one; public and bearer-only clients have none. `secret` appears in get and list only for confidential clients. A body `secret` on update is ignored (secrets belong to the client-secrets slice). `registrationToken` is never read or written.
- Delete removes the client's rows everywhere: the foreign-key graph from `purge("client", "id", id)`, plus the logical references that carry a client id and no foreign key (`user_session` client sessions and offline client sessions whose `client_id` is the client). Users and roles of the client are out of scope but their rows owned by the client (client roles in `keycloak_role` with `client = id`) are removed by `purge` if reachable by foreign key; anything else is a deferred minor.
- A realm's own admin client set (`realm-management`, `account`, ...) is not special here: deleting works the same. The `admin-cli` client of `master` used by the token endpoint is the only exception: deleting a client of `master` named `admin-cli` is 400 `Cannot delete the admin console client.`
- Rust style, handlers and tests follow `AGENTS.md`.

## Review Focus

- A client of another realm through this realm's path: get, update, delete all 404, nothing changes. Test: `a_client_of_another_realm_is_not_reachable`.
- `clientId` case and conflicts: `Web` and `web` are different clients, the same name twice is 409 on create and on update, a client may keep its own name on update. Test: `client_ids_are_unique_per_realm`.
- A list filter with `%`, `_`, `'` or NUL matches literally or is 400, never 500; paging is bounded as for users. Test: `filters_treat_wildcards_as_text`, `paging_values_are_bounded`.
- A secret never appears for public clients, is generated for confidential ones, and cannot be changed by update. Test: `secrets_follow_the_client_type`.
- Replacing `redirectUris`, `webOrigins` and `attributes` replaces the set exactly (no merge, no duplicates); absent keys leave them alone; empty arrays clear them. Test: `collections_replace_on_update`.
- Deleting a client removes its attributes, redirect URIs, web origins, scope links and sessions, and nothing of another client. Test: `deleting_a_client_removes_everything_that_belongs_to_it` (whole-database snapshot, as in slices 2 and 3).
- A deleted client can no longer be used at the token endpoint. Test: `a_deleted_client_cannot_log_in`.

---

### Task 1: Lookups, representation, get

**Files:**
- Create: `src/actions/clients/mod.rs`, `lookup.rs`, `representation.rs`, `src/http/handlers/clients.rs`, `tests/clients.rs`
- Modify: `src/actions/mod.rs`, `src/http/handlers/mod.rs`, `src/routes/keycloak.rs`

**Interfaces:**
- Consumes: `realm_by_name`, `admin_error`, `admin_body::raw_json`, `escape_segment`.
- Produces: `lookup::client_in_realm(realm_id: &str, client_uuid: &str) -> laravel::Result<Option<Client>>` (`None` for NUL); `representation::client_json(client: &Client) -> laravel::Result<Value>`; handler `clients::show(Params<(String, String)>)`.

- [ ] **Step 1: Write failing tests** in `tests/clients.rs` (helpers copied from `tests/users.rs`: `admin_token`, `realm_row`; plus `client_row(realm, id, client_id)`): `reading_a_client_requires_a_token`, `an_admin_gets_a_client` (all keys above present, attributes/redirectUris/webOrigins from rows, no `registrationToken`), `an_unknown_client_or_realm_is_a_404`, `a_client_of_another_realm_is_not_reachable` (GET half), `secrets_follow_the_client_type` (read half: public has no `secret`, confidential has).
- [ ] **Step 2:** Run `cargo test --test clients`. Expected: FAIL (404 or compile errors).
- [ ] **Step 3:** Implement the functions above and the route `GET /realms/{realm}/clients/{client-uuid}` in the `/admin` group.
- [ ] **Step 4:** Run `cargo test --test clients`. Expected: PASS.
- [ ] **Step 5:** Commit `src tests` with message "get clients".

### Task 2: List with filters

**Files:** Create `src/actions/clients/search.rs`; modify `src/http/handlers/clients.rs`, `src/routes/keycloak.rs`, `tests/clients.rs`.

**Interfaces:** Produces `search::find(realm_id: &str, filter: &ClientFilter, first: Option<i64>, max: Option<i64>) -> Result<Result<Vec<Client>, String>>` (inner `Err` is a 400 message); `ClientFilter { client_id: Option<String>, search: bool, q: Option<String> }`; handler `clients::index` (register before `/clients/{client-uuid}`).

- [ ] **Step 1: Write failing tests**: `listing_clients_requires_a_token`, `an_admin_lists_the_clients_of_a_realm` (ordered by `client_id`, scoped to the realm), `client_id_filter_is_exact_unless_search_is_true` (`clientId=web` exact; with `search=true` case-insensitive contains), `q_matches_attributes` (`q=key:value` pairs, space-separated, ANDed, exact; a pair without `:` is 400), `filters_treat_wildcards_as_text` (`%`, `_`, `'`; NUL is 400), `paging_values_are_bounded` (same rules as users: default 100, cap 1000, bad values fall back), `viewable_only_changes_nothing_for_an_admin` (`viewableOnly=true` still lists all).
- [ ] **Step 2:** Run `cargo test --test clients`. Expected: new tests FAIL.
- [ ] **Step 3:** Implement `find` with `db::table("client")` and bound filters (escaped `contains`; `exists` subqueries on `client_attributes`). Handler maps `Err(message)` to 400.
- [ ] **Step 4:** Run `cargo test --test clients`. Expected: PASS.
- [ ] **Step 5:** Commit `src tests` with message "list clients".

### Task 3: Create

**Files:** Create `src/actions/clients/lifecycle.rs`; modify `representation.rs` (add `validate`), `src/http/handlers/clients.rs`, `src/routes/keycloak.rs`, `tests/clients.rs`.

**Interfaces:** Produces `representation::validate(body: &Value) -> Result<(), String>`; `lifecycle::ClientOutcome { Saved(String), IdUsed }`; `lifecycle::create_client(realm: &Realm, body: &Map<String, Value>) -> laravel::Result<ClientOutcome>`; handler `clients::store`.

- [ ] **Step 1: Write failing tests**: `creating_a_client_requires_a_token`, `an_admin_creates_a_client` (201, `Location`, defaults from Global Constraints, redirect URIs, web origins and attributes stored, nested ignored keys do nothing), `client_ids_are_unique_per_realm` (create half; `Web` and `web` both fine, same twice 409, other realm fine), `secrets_follow_the_client_type` (create half: generated for confidential, none for public and bearer-only, supplied one kept), `invalid_bodies_are_rejected` (non-object, missing or blank or over-long or NUL or control-character `clientId`, non-boolean flags, non-array `redirectUris`, non-string items, over-long values, bad JSON → 400 with `errorMessage`, nothing created), `creating_a_client_in_an_unknown_realm_is_a_404`, `a_created_public_client_can_log_in` (public client with direct grants, user logs in through the token endpoint).
- [ ] **Step 2:** Run. Expected: new tests FAIL.
- [ ] **Step 3:** Implement. One transaction writes the client and its three child tables; pre-check the name, then re-check after a unique violation.
- [ ] **Step 4:** Run `cargo test --test clients`. Expected: PASS.
- [ ] **Step 5:** Commit `src tests` with message "create clients".

### Task 4: Update

**Files:** Modify `lifecycle.rs`, `src/http/handlers/clients.rs`, `src/routes/keycloak.rs`, `tests/clients.rs`.

**Interfaces:** Produces `lifecycle::update_client(realm: &Realm, client: &Client, body: &Map<String, Value>) -> laravel::Result<ClientOutcome>`; handler `clients::update`.

- [ ] **Step 1: Write failing tests**: `updating_a_client_requires_a_token`, `an_admin_updates_a_client` (204; changed fields stored, absent fields kept, `id` in the body ignored, blank string clears a text field), `collections_replace_on_update`, `client_ids_are_unique_per_realm` (update half: taking another client's id is 409 and changes nothing; keeping its own is fine), `a_secret_in_an_update_is_ignored`, `invalid_update_bodies_are_rejected`, `updating_a_client_of_another_realm_or_an_unknown_client_is_a_404`.
- [ ] **Step 2:** Run. Expected: new tests FAIL.
- [ ] **Step 3:** Implement in one transaction; only changed columns are written.
- [ ] **Step 4:** Run `cargo test --test clients`. Expected: PASS.
- [ ] **Step 5:** Commit `src tests` with message "update clients".

### Task 5: Delete

**Files:** Modify `lifecycle.rs`, `src/http/handlers/clients.rs`, `src/routes/keycloak.rs`, `tests/clients.rs`.

**Interfaces:** Consumes `realms::lifecycle::{purge, purge_sessions_where}` (extend `purge_sessions_where` or add a sibling for client sessions if `client_id` is the column). Produces `lifecycle::delete_client(client_id: &str) -> laravel::Result<()>`; handler `clients::destroy`.

- [ ] **Step 1: Write failing tests**: `deleting_a_client_requires_a_token`, `deleting_a_client_removes_everything_that_belongs_to_it` (fill two clients with attributes, redirect URIs, web origins, a client scope link, a client session and offline client session; snapshot the whole database before the doomed client exists and compare after delete), `a_deleted_client_cannot_log_in`, `deleting_a_client_of_another_realm_or_an_unknown_client_is_a_404`, `the_master_admin_client_cannot_be_deleted` (400).
- [ ] **Step 2:** Run. Expected: new tests FAIL.
- [ ] **Step 3:** Implement: client sessions first, then `purge("client", "id", id)`, in one transaction.
- [ ] **Step 4:** Run `cargo test`. Expected: PASS.
- [ ] **Step 5:** Commit `src tests` with message "delete clients".

### Task 6: Whole-slice checks

- [ ] **Step 1:** `cargo fmt`, then `cargo clippy --all-targets`. Expected: no warnings.
- [ ] **Step 2:** `DATABASE_URL=postgres://postgres:secret@127.0.0.1/laravel cargo test`. Expected: all pass.
- [ ] **Step 3:** Amend `openspec/specs/clients/spec.md` for rulings made here (404 for another realm's client, 400 and 409 scenarios, secret rules, list filter 400s). Run `npx openspec validate --specs --no-interactive`. Expected: 58 passed.
- [ ] **Step 4:** Run the coverage check (417 operations, each in exactly one spec). Expected: 417 present, 0 missing, 0 duplicate, extras only `GET /admin/whoami` and the token endpoint.
- [ ] **Step 5:** `cargo run -- route:list`. Expected: the 5 client routes under the `/admin` group.
- [ ] **Step 6:** Commit any formatting or spec change with message "format and specs".
