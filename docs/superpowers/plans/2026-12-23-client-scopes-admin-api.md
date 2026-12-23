# Client Scopes Admin API Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Create, read, change and delete the client scopes of a realm, on `/client-scopes` and the legacy `/client-templates` alias.

**Architecture:** One action layer in `src/actions/client_scopes/` (`lookup.rs`, `representation.rs`, `lifecycle.rs`) and one handler module `src/http/handlers/client_scopes.rs` with the five standard actions. The legacy alias registers the same five handlers on a second path. Same patterns as slices 2 to 7 (`raw_json`, `admin_error`, `lock_realm`, `purge`).

**Tech Stack:** Laravel for Rust 0.4 (Postgres), `serde_json`. No new crates.

**Spec:** `openspec/specs/client-scopes/spec.md` (10 operations). Conventions: `docs/superpowers/plans/2026-12-23-roles-admin-api.md`.

## Scope

In: `GET|POST /admin/realms/{realm}/client-scopes`, `GET|PUT|DELETE /client-scopes/{client-scope-id}`, and the same five on `/client-templates`.

Out (later slices): protocol mappers of scopes (`protocol-mappers-of-client-scopes`), scope mappings, default and optional scope assignments of realms and clients, scope evaluation. A scope's protocol mappers are shown on reads and are not written here.

## Global Constraints

- Rules from slices 2 to 7 hold: `{realm}` is the realm name; errors are `{"errorMessage": "..."}` through `admin_error`; unknown realm 404 `Realm not found.`, unknown scope (or one of another realm, or a NUL id) 404 `Client scope not found.`; values the database cannot hold (over 255 characters, NUL) give 400, never 500; bodies are read with `raw_json` (invalid JSON or a non-object is 400); every ordered query ends with `id`. Tests run with `DATABASE_URL=postgres://postgres:secret@127.0.0.1/laravel cargo test`.
- Row: `client_scope(id, name, realm_id, description, protocol)`, unique `(realm_id, name)`; attributes in `client_scope_attributes(scope_id, name, value)` (one string per name, value at most 2048 characters).
- Fields: `name` required on create, trimmed, 1 to 255 characters, no control characters; a taken name is 409 `Client scope already exists.` (`db::is_unique_violation` for the race). `protocol` is `openid-connect` (default) or `saml`, anything else 400 `Unknown protocol.`. `description` is an optional string of at most 255 characters; an empty one on update clears it. `attributes` is an object whose values are strings, numbers or booleans (stored as text, at most 2048 characters), names 1 to 255 characters without NUL, at most 200 entries; present on write replaces the whole map, absent leaves it alone. `id` on create is honoured (1 to 36 characters, no control characters; a used id is 409). `protocolMappers` and other unknown keys are ignored on writes.
- Representation: `{id, name, description (omitted when null), protocol, attributes: {name: "value"}, protocolMappers: [...]}`; `attributes` is always present (`{}` when none); `protocolMappers` is present only when the scope has mappers, each `{id, name, protocol, protocolMapper, consentRequired: false, config: {name: "value"}}` ordered `name, id`. Lists are not paged, ordered `name, id`, and use one query per kind (attributes, mappers, mapper configs) for the whole list.
- Success codes: list 200, create 201 with `Location: {APP_URL}/admin/realms/{realm}/client-scopes/{id}` (percent-encoded, as `escape_segment` does, also for the alias) and empty body, get 200, update 204, delete 204.
- Update changes name, description, protocol and attributes of the present keys; a rename to a taken name is 409.
- Delete removes the scope, its attributes, its mappers and their configs, its scope-role mappings, and every assignment: add `default_client_scope.scope_id`, `user_consent_client_scope.scope_id` and `fed_user_consent_cl_scope.scope_id` → `client_scope.id` to `LOGICAL_REFERENCES` in `src/actions/realms/lifecycle.rs` (`client_scope_client.scope_id` is already there). Delete is never 400: the spec's "in use or protected" case does not exist here, so the spec is amended.
- Writes (`POST`, `PUT`, `DELETE`) run in `db::transaction` after `lock_realm(realm_id)` (404 `Realm not found.` when it reports the realm gone), re-reading the scope inside the lock.
- Rust style, handlers and tests follow `AGENTS.md`.

## Review Focus

- A scope of another realm through every route, a NUL or oversized id: 404, nothing changes. Test: `a_scope_of_another_realm_is_not_reachable`.
- Names: 409 on create and rename, same name in another realm fine, case-sensitive, unicode and spaces. Test: `names_are_unique_per_realm`.
- Delete removes attributes, mappers and configs, role mappings and assignments, and nothing of other scopes. Test: `deleting_a_scope_removes_its_rows` (counts before and after, for each table).
- Hostile bodies: non-object, wrong types, huge values, 201 attributes, NUL never 500. Test: `invalid_scopes_are_400`.
- Attribute replace semantics: present replaces, absent keeps, `{}` clears. Test: `attributes_are_replaced_as_a_whole`.

---

### Task 1: Read side

**Files:**
- Create: `src/actions/client_scopes/{mod,lookup,representation}.rs`, `src/http/handlers/client_scopes.rs`, `tests/client_scopes.rs`
- Modify: `src/actions/mod.rs`, `src/http/handlers/mod.rs`, `src/routes/keycloak.rs`

**Interfaces:**
- Produces: `lookup::scope_in_realm(realm_id, scope_id) -> Result<Option<ClientScope>>` (`None` for NUL); `representation::scope_json(&ClientScope) -> Result<Value>`, `scopes_json(&[ClientScope]) -> Result<Vec<Value>>`; handlers `client_scopes::{index, show}` registered on `/client-scopes` and `/client-templates`.
- [ ] **Step 1: Write failing tests**: `client_scope_routes_require_a_token`, `an_admin_lists_client_scopes` (ordered, other realms excluded, attributes, protocolMappers with config, omitted when none), `an_admin_gets_a_client_scope`, `a_scope_of_another_realm_is_not_reachable`, `the_legacy_alias_reads_the_same_scopes`.
- [ ] **Step 2:** Run `cargo test --test client_scopes`. Expected: FAIL.
- [ ] **Step 3:** Implement.
- [ ] **Step 4:** Run `cargo test --test client_scopes`. Expected: PASS.
- [ ] **Step 5:** Commit `src tests` with message "get client scopes".

### Task 2: Create

**Files:** Create `src/actions/client_scopes/lifecycle.rs`; modify `representation.rs` (`validate`), `client_scopes.rs`, routes, tests.
**Interfaces:** Produces `representation::validate(&Value) -> Result<(), String>`, `lifecycle::ScopeOutcome { Saved(String), NameUsed, NotFound }`, `lifecycle::create_scope(realm: &Realm, body: &Map<String, Value>) -> Result<ScopeOutcome>`, `lifecycle::replace_attributes(scope_id, &Map) -> Result<()>`; handler `client_scopes::store` (also on the alias).
- [ ] **Step 1: Write failing tests**: `an_admin_creates_a_client_scope` (201, Location, defaults, attributes stored, supplied id, saml), `names_are_unique_per_realm` (create side), `invalid_scopes_are_400` (create side), and the alias creates too.
- [ ] **Step 2:** Run. Expected: new tests FAIL.
- [ ] **Step 3:** Implement: transaction, `lock_realm`, name check, insert, attributes.
- [ ] **Step 4:** Run `cargo test --test client_scopes`. Expected: PASS.
- [ ] **Step 5:** Commit `src tests` with message "create client scopes".

### Task 3: Update

**Files:** Modify `lifecycle.rs`, `client_scopes.rs`, routes, tests.
**Interfaces:** Produces `lifecycle::update_scope(realm: &Realm, scope_id: &str, body: &Map<String, Value>) -> Result<ScopeOutcome>` (`NotFound` when the scope is gone inside the lock); handler `client_scopes::update`.
- [ ] **Step 1: Write failing tests**: `an_admin_updates_a_client_scope` (name, description, empty description clears, protocol), `attributes_are_replaced_as_a_whole`, `names_are_unique_per_realm` (rename side, renaming to its own name is fine), `invalid_scopes_are_400` (update side), unknown scope 404.
- [ ] **Step 2:** Run. Expected: new tests FAIL.
- [ ] **Step 3:** Implement: transaction, `lock_realm`, re-read, name check excluding itself, update only present keys.
- [ ] **Step 4:** Run `cargo test --test client_scopes`. Expected: PASS.
- [ ] **Step 5:** Commit `src tests` with message "update client scopes".

### Task 4: Delete

**Files:** Modify `lifecycle.rs`, `client_scopes.rs`, routes, `src/actions/realms/lifecycle.rs` (three `LOGICAL_REFERENCES`), tests.
**Interfaces:** Produces `lifecycle::delete_scope(realm_id, scope_id) -> Result<bool>` (false when the realm or scope is gone); handler `client_scopes::destroy`.
- [ ] **Step 1: Write failing tests**: `an_admin_deletes_a_client_scope` (204, then 404, alias too), `deleting_a_scope_removes_its_rows` (attributes, mapper and config, `client_scope_role_mapping`, `client_scope_client`, `default_client_scope`, `user_consent_client_scope` rows go; a second scope's rows stay).
- [ ] **Step 2:** Run. Expected: FAIL.
- [ ] **Step 3:** Implement: transaction, `lock_realm`, re-read, `purge("client_scope", "id", id)`.
- [ ] **Step 4:** Run `cargo test --test client_scopes`. Expected: PASS. Mutation check: remove the three new `LOGICAL_REFERENCES`; `deleting_a_scope_removes_its_rows` must fail.
- [ ] **Step 5:** Commit `src tests` with message "delete client scopes".

### Task 5: Whole-slice checks

- [ ] **Step 1:** `cargo fmt`, then `cargo clippy --all-targets`. Expected: no warnings.
- [ ] **Step 2:** `DATABASE_URL=postgres://postgres:secret@127.0.0.1/laravel cargo test`. Expected: all pass.
- [ ] **Step 3:** Amend `openspec/specs/client-scopes/spec.md` for the rulings (409 texts, 400 invalid body on create, delete never 400 and removes assignments, 404 unknown scope). Run `npx openspec validate --specs --no-interactive`. Expected: 58 passed.
- [ ] **Step 4:** `cargo run -- route:list`. Expected: 10 routes (`client-scopes` and `client-templates`) under the `/admin` group.
- [ ] **Step 5:** Commit any formatting or spec change with message "format and specs".
