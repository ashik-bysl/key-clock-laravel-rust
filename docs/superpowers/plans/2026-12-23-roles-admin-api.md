# Roles Admin API Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Realm roles, client roles and roles by id: CRUD, composites, and the users and groups that hold a role.

**Architecture:** One action layer in `src/actions/roles/` (`lookup.rs`, `representation.rs`, `search.rs`, `lifecycle.rs`, `composites.rs`, `holders.rs`) that works on a `keycloak_role` row, whatever its container. Thin handlers per route family: `realm_roles.rs`, `client_roles.rs`, `roles_by_id.rs` (CRUD) and `realm_role_composites.rs`, `client_role_composites.rs`, `role_composites_by_id.rs`, `realm_role_holders.rs`, `client_role_holders.rs`. Same patterns as slices 2 to 5, including `http::admin_body::raw_json`.

**Tech Stack:** Laravel for Rust 0.4 (Postgres), `serde_json`. No new crates.

**Spec:** `openspec/specs/realm-roles/spec.md`, `client-roles/spec.md`, `roles-by-id/spec.md`, minus the management permission requirements. Conventions: `docs/superpowers/plans/2026-12-23-groups-admin-api.md`.

## Scope

In (32 operations):
- `GET|POST /admin/realms/{realm}/roles`, `GET|PUT|DELETE /roles/{role-name}`, and the same five on `/clients/{client-uuid}/roles`.
- `GET|PUT|DELETE /roles-by-id/{role-id}`.
- Composites on all three: `GET|POST|DELETE .../composites`, `GET .../composites/realm`, `GET .../composites/clients/{clientUuid}`.
- `GET .../roles/{role-name}/users` and `/groups`, for realm and client roles.

Out (later): every `management/permissions` route (6), user and group role mappings, default roles.

## Global Constraints

- Rules from slices 2 to 5 hold: `{realm}` is the realm name; errors are `{"errorMessage": "..."}` through `admin_error`; unknown realm 404 `Realm not found.`, unknown client 404 `Client not found.`, unknown role 404 `Role not found.`; values the database cannot hold (over 255 characters, NUL) give 400, never 500; bodies are read with `raw_json`; a NUL in a path segment or filter is 404 or 400, never 500; every paged query ends with `id` as a tie-breaker. Tests run with `DATABASE_URL=postgres://postgres:secret@127.0.0.1/laravel cargo test`.
- A role belongs to a realm (`realm_id`) and, for client roles (`client_role = true`), to a client (`client` = client uuid). A role of another realm, or of another client than the path names, is 404 on every route, including role ids in composite bodies.
- Rows: realm role `realm_id = realm.id`, `realm = realm.id`, `client_realm_constraint = realm.id`; client role `realm_id = realm.id`, `client = client uuid`, `client_realm_constraint = client uuid`. The unique index `(name, client_realm_constraint)` guards races; also check by `realm_id`/`client` in code, because the seeded `admin` role has a NULL constraint. Names are case-sensitive and unique per container: the same name in the realm and in a client, or in two clients, is fine; a taken name gives 409 (`db::is_unique_violation` for the race).
- Name: required on create, trimmed, 1 to 255 characters, no control characters. Description: optional string, at most 255 characters. Attributes: name to array of strings (a scalar is one value; numbers and booleans become text), names and values 1 to 255 characters; present on write replaces the whole map, absent leaves it alone. A request `id`, `composite`, `clientRole`, `containerId`, `composites` are ignored.
- Representation: `id`, `name`, `description` (omitted when null), `composite` (true when the role has children), `clientRole`, `containerId` (realm id or client uuid), `attributes` (full form only). Lists and composite lists are brief (no `attributes`) unless `briefRepresentation=false` on the role list. Role lists: `search` is case-insensitive contains on name, ordered by `name, id`, `first` and `max` page them (defaults 0 and 100, cap 1000; reuse `groups::search::page`, moving it to a shared place if needed). Composite lists are not paged, except by id (`search`, `first`, `max`).
- Success codes: list 200, create 201 with `Location: {APP_URL}/admin/realms/{realm}[/clients/{uuid}]/roles/{name}` (percent-encoded, as `escape_segment` does) and empty body, get 200, update 204, delete 204, composite add and remove 204, holders 200.
- Update changes description and attributes; a `name` that differs renames the role (409 when taken). Rename and delete are 400 for the `admin` role of the `master` realm (it would lock out the admin API); delete is 400 for the realm's `default_role`.
- Delete removes the role, its attributes, its composite rows in both directions, and every mapping row: add `user_role_mapping`, `group_role_mapping`, `fed_user_role_mapping`, `scope_mapping`, `client_scope_role_mapping` and `client_session_role` `.role_id` → `keycloak_role.id` to `LOGICAL_REFERENCES` in `src/actions/realms/lifecycle.rs` (this also cleans role references when a client is deleted). Children of the deleted role stay.
- Composites: `POST` takes an array of role representations and uses their `id`; an unknown id, or a role of another realm, is 404 and nothing is added; adding a role already a child is a no-op; a role added to itself, or any add that makes a cycle (the child already has the parent among its descendants), is 400 `A role cannot be a composite of itself.`. `DELETE` removes the listed children; ids that are not children are ignored, unknown ids are 404. Descent is iterative with a visited set. All composite writes, delete, rename and create run inside `db::transaction` after `lock_realm(realm_id)`, which is made `pub` in `src/actions/realms/lifecycle.rs` and shared with groups; re-read the role inside the lock.
- Holders: `users` returns users with the role mapped directly (not through groups or composites) in the role's realm, ordered `username, id`, `briefRepresentation` default false (true gives `id`, `username`, `firstName`, `lastName`, `email` only); `groups` returns groups holding it, ordered `name, id`, brief default true; both page by `first`, `max` (default 100, cap 1000).
- Rust style, handlers and tests follow `AGENTS.md`.

## Review Focus

- A role of another realm or another client through every route family, and foreign ids in composite bodies: 404, nothing changes. Test: `a_role_of_another_realm_or_client_is_not_reachable` in each test file.
- Composite cycles: self, two-step, long chain (not a stack overflow or hang), diamond (not a false cycle). Test: `composites_cannot_form_a_cycle`.
- Delete removes mappings, composites in both directions and attributes, and nothing else; protected roles stay. Tests: `deleting_a_role_removes_its_rows` (whole-database snapshot), `protected_roles_cannot_be_deleted_or_renamed`.
- Name rules: same name across containers fine, 409 inside one, rename clash, case-sensitive, spaces and unicode in the path. Tests: `names_are_unique_per_container`, `names_with_spaces_and_unicode_resolve`.
- Filters and paging: `%`, `_`, `\`, NUL never 500; cap asserted with enough rows; holders page without repeats when group names repeat. Tests: `filters_treat_wildcards_as_text`, `paging_values_are_bounded`, `holders_page_stably`.

---

### Task 1: Realm roles, read side

**Files:**
- Create: `src/actions/roles/{mod,lookup,representation,search}.rs`, `src/http/handlers/realm_roles.rs`, `tests/realm_roles.rs`
- Modify: `src/actions/mod.rs`, `src/http/handlers/mod.rs`, `src/routes/keycloak.rs`, `src/actions/groups/search.rs` (move `page`)

**Interfaces:**
- Produces: `lookup::role_named(realm_id, client: Option<&str>, name) -> Result<Option<KeycloakRole>>`, `lookup::role_in_realm(realm_id, role_id) -> Result<Option<KeycloakRole>>` (`None` for NUL); `representation::role_json(&KeycloakRole, full: bool) -> Result<Value>`, `roles_json(&[KeycloakRole], full: bool) -> Result<Vec<Value>>` (one attribute query), `attributes_for(ids: &[String]) -> Result<HashMap<String, Map<String, Value>>>`, `composite_flags(ids) -> Result<HashSet<String>>`; `search::find(realm_id, client: Option<&str>, search: Option<&str>, first, max) -> Result<Vec<KeycloakRole>>`; handlers `realm_roles::index`, `realm_roles::show`.
- [ ] **Step 1: Write failing tests**: `reading_roles_requires_a_token`, `an_admin_lists_realm_roles` (ordered, brief by default, `briefRepresentation=false` has attributes, client roles and other realms excluded, `composite` flag), `an_admin_gets_a_realm_role`, `unknown_roles_and_realms_are_404`, `names_with_spaces_and_unicode_resolve`, `filters_treat_wildcards_as_text`, `paging_values_are_bounded` (1005 roles).
- [ ] **Step 2:** Run `cargo test --test realm_roles`. Expected: FAIL.
- [ ] **Step 3:** Implement; routes `GET /realms/{realm}/roles` and `/roles/{role-name}`.
- [ ] **Step 4:** Run `cargo test --test realm_roles`. Expected: PASS.
- [ ] **Step 5:** Commit `src tests` with message "get realm roles".

### Task 2: Create, update, delete realm roles

**Files:** Create `src/actions/roles/lifecycle.rs`; modify `representation.rs` (`validate`), `realm_roles.rs`, `src/actions/realms/lifecycle.rs` (`lock_realm` pub, `LOGICAL_REFERENCES`), `src/actions/groups/lifecycle.rs` (use the shared `lock_realm`), routes, `tests/realm_roles.rs`.
**Interfaces:** Produces `lifecycle::RoleOutcome { Created(String), Saved, NameUsed, NotFound, Protected }`, `create_role(realm: &Realm, client: Option<&Client>, body: &Map<String, Value>) -> Result<RoleOutcome>`, `update_role(realm: &Realm, role_id: &str, body) -> Result<RoleOutcome>`, `delete_role(realm: &Realm, role_id: &str) -> Result<RoleOutcome>` (`Saved` when deleted); handlers `realm_roles::store`, `update`, `destroy`.
- [ ] **Step 1: Write failing tests**: `changing_roles_requires_a_token`, `an_admin_creates_a_realm_role` (201, Location, attributes, ignored keys), `names_are_unique_per_container`, `invalid_bodies_are_rejected`, `an_admin_updates_a_realm_role` (description, attributes replace, absent keeps, rename, 409 on clash), `protected_roles_cannot_be_deleted_or_renamed` (master `admin`, realm `default_role`), `deleting_a_role_removes_its_rows` (attributes, composites both ways, user, group, scope and session mappings; keeper role; whole-database snapshot), `deleting_a_realm_still_works_with_roles`.
- [ ] **Step 2:** Run. Expected: new tests FAIL.
- [ ] **Step 3:** Implement: pre-check the name, re-check on unique violation; each write in a transaction after `lock_realm`; delete with `purge("keycloak_role", "id", id)`.
- [ ] **Step 4:** Run `cargo test`. Expected: PASS (groups tests included).
- [ ] **Step 5:** Commit `src tests` with message "create, update and delete realm roles".

### Task 3: Client roles

**Files:** Create `src/http/handlers/client_roles.rs`, `tests/client_roles.rs`; modify `routes`, `handlers/mod.rs`.
**Interfaces:** Consumes Tasks 1 and 2. Produces handlers `client_roles::{index, store, show, update, destroy}` on `/clients/{client-uuid}/roles[/{role-name}]` (resolve the client with `clients::lookup::client_in_realm`, then call the shared actions with `Some(client.id)`).
- [ ] **Step 1: Write failing tests** (client-scoped copies of the Task 1 and 2 behaviors): `client_role_routes_require_a_token`, `an_admin_creates_lists_and_gets_client_roles`, `a_role_of_another_realm_or_client_is_not_reachable`, `names_are_unique_per_container` (same name in realm and two clients is fine), `an_admin_updates_and_deletes_a_client_role`, `deleting_a_client_removes_its_roles_and_their_mappings`.
- [ ] **Step 2:** Run `cargo test --test client_roles`. Expected: FAIL.
- [ ] **Step 3:** Implement the five thin handlers.
- [ ] **Step 4:** Run `cargo test --test client_roles --test clients`. Expected: PASS.
- [ ] **Step 5:** Commit `src tests` with message "client roles".

### Task 4: Roles by id

**Files:** Create `src/http/handlers/roles_by_id.rs`, `tests/roles_by_id.rs`; modify routes.
**Interfaces:** Produces `roles_by_id::{show, update, destroy}` on `/roles-by-id/{role-id}`, using `lookup::role_in_realm`.
- [ ] **Step 1: Write failing tests**: `roles_by_id_requires_a_token`, `an_admin_gets_updates_and_deletes_a_role_by_id` (realm and client role), `a_role_of_another_realm_is_not_reachable`, `protected_roles_cannot_be_deleted_or_renamed` (by id).
- [ ] **Step 2:** Run `cargo test --test roles_by_id`. Expected: FAIL.
- [ ] **Step 3:** Implement.
- [ ] **Step 4:** Run `cargo test --test roles_by_id`. Expected: PASS.
- [ ] **Step 5:** Commit `src tests` with message "roles by id".

### Task 5: Composites

**Files:** Create `src/actions/roles/composites.rs`, `src/http/handlers/{realm_role_composites,client_role_composites,role_composites_by_id}.rs`; modify routes, the three test files.
**Interfaces:** Produces `composites::children(role_id) -> Result<Vec<KeycloakRole>>` (ordered `name, id`), `composites::add(realm_id, role_id, ids: &[String]) -> Result<CompositeOutcome>`, `remove(..)`, with `CompositeOutcome { Done, NotFound, Cycle }`; handlers `index`, `store`, `destroy`, `realm`, `clients` in each module (`role_composites_by_id::index` takes `search`, `first`, `max`).
- [ ] **Step 1: Write failing tests** (in `tests/realm_roles.rs`, `client_roles.rs`, `roles_by_id.rs`): `an_admin_adds_lists_and_removes_composites` (mix of realm and client children, `composites/realm`, `composites/clients/{uuid}`, the `composite` flag flips), `composites_cannot_form_a_cycle` (self, two-step, 300-link chain, diamond allowed), `composites_with_unknown_or_foreign_roles_are_404` (nothing added), `composite_routes_require_a_token`.
- [ ] **Step 2:** Run. Expected: new tests FAIL.
- [ ] **Step 3:** Implement: transaction, `lock_realm`, re-read, visited-set descent.
- [ ] **Step 4:** Run `cargo test`. Expected: PASS.
- [ ] **Step 5:** Commit `src tests` with message "role composites".

### Task 6: Holders

**Files:** Create `src/actions/roles/holders.rs`, `src/http/handlers/{realm_role_holders,client_role_holders}.rs`; modify routes, `tests/realm_roles.rs`, `tests/client_roles.rs`.
**Interfaces:** Produces `holders::users(role_id, first, max) -> Result<Vec<UserEntity>>`, `holders::groups(role_id, first, max) -> Result<Vec<KeycloakGroup>>`; handlers `users`, `groups` in each module (reuse `users::representation::user_json` and `groups::representation::group_json`).
- [ ] **Step 1: Write failing tests**: `an_admin_lists_users_with_a_role` (direct holders only, brief and full, paging, another realm's users excluded), `an_admin_lists_groups_with_a_role`, `holders_page_stably` (repeated group names), `holder_routes_require_a_token_and_a_known_role`.
- [ ] **Step 2:** Run. Expected: new tests FAIL.
- [ ] **Step 3:** Implement with a join through `user_role_mapping` and `group_role_mapping`, bounded paging.
- [ ] **Step 4:** Run `cargo test`. Expected: PASS.
- [ ] **Step 5:** Commit `src tests` with message "role holders".

### Task 7: Whole-slice checks

- [ ] **Step 1:** `cargo fmt`, then `cargo clippy --all-targets`. Expected: no warnings.
- [ ] **Step 2:** `DATABASE_URL=postgres://postgres:secret@127.0.0.1/laravel cargo test`. Expected: all pass.
- [ ] **Step 3:** Amend the three role specs for rulings made here (404 scenarios on by-id, 400 cycle and protected roles, 409 rename, defaults). Run `npx openspec validate --specs --no-interactive`. Expected: 58 passed.
- [ ] **Step 4:** `cargo run -- route:list`. Expected: the 32 role routes under the `/admin` group.
- [ ] **Step 5:** Commit any formatting or spec change with message "format and specs".
