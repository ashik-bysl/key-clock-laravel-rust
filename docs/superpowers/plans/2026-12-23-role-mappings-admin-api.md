# Role Mappings Admin API Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Map realm roles and client roles to users and groups: list all mappings, list, add and remove per level, list assignable roles, list effective roles.

**Architecture:** One action layer in `src/actions/role_mappings/` that works on an `Owner` (a user or a group) and a `Level` (realm roles, or the roles of one client): `owner.rs` (which table and column), `direct.rs` (list, add, remove), `effective.rs` (assignable and effective roles), `representation.rs` (the all-mappings JSON). Thin handlers per route family and sub-resource: `user_role_mappings.rs`, `user_realm_role_mappings.rs`, `user_client_role_mappings.rs`, and the same three for groups. Same patterns as slices 2 to 6, reusing `actions::roles` (lookup, `roles_json`, `composites`).

**Tech Stack:** Laravel for Rust 0.4 (Postgres), `serde_json`. No new crates.

**Spec:** `openspec/specs/user-role-mappings/spec.md`, `user-client-role-mappings/spec.md`, `group-role-mappings/spec.md`, `group-client-role-mappings/spec.md` (22 operations). Conventions: `docs/superpowers/plans/2026-12-23-roles-admin-api.md`.

## Scope

In: for users (`/users/{user-id}`) and groups (`/groups/{group-id}`): `GET .../role-mappings`; `GET|POST|DELETE .../role-mappings/realm`, `GET .../realm/available`, `GET .../realm/composite`; `GET|POST|DELETE .../role-mappings/clients/{client-id}`, `GET .../clients/{client-id}/available`, `GET .../clients/{client-id}/composite`. `{client-id}` is the client's uuid (`client.id`).

Out (later): organization group mappings, federated-user mappings (`fed_user_role_mapping`), default roles, user group membership routes.

## Global Constraints

- Rules from slices 2 to 6 hold: `{realm}` is the realm name; errors are `{"errorMessage": "..."}` through `admin_error`; unknown realm 404 `Realm not found.`, unknown user 404 `User not found.`, unknown group 404 `Group not found.`, unknown client 404 `Client not found.`, unknown role 404 `Role not found.`; NUL or oversized ids give 404 or 400, never 500; bodies are read with `raw_json`; every ordered query ends with `id`. Tests run with `DATABASE_URL=postgres://postgres:secret@127.0.0.1/laravel cargo test`.
- Tables: users `user_role_mapping(role_id, user_id)`, groups `group_role_mapping(role_id, group_id)`; membership `user_group_membership(group_id, user_id)`. Owners and clients of another realm are 404 on every route.
- Levels: realm level is roles with `client_role = false` of the realm; client level is the roles of the client in the path. A mapping row is only ever written for a role of the matching level.
- Representation: roles are brief `RoleRepresentation` through `roles_json(&roles, false)`, ordered `name, id`; lists are not paged (the API has no paging parameters). `GET .../role-mappings` returns `{"realmMappings": [roles], "clientMappings": {"<clientId>": {"id": "<client uuid>", "client": "<clientId>", "mappings": [roles]}}}` for direct mappings; empty parts are omitted (`{}` for none).
- Add (`POST`): the body is an array (at most 1000) of role representations, each with string `id` and string `name`; a role must exist at that level with that id and that name, else 404 `Role not found.` and nothing is added (Keycloak's rule). Adding a mapped role is a no-op. Success 204.
- Remove (`DELETE`): same body rules and 404 rule; roles that are not mapped are ignored; an absent or empty body (no content at all) removes every direct mapping of that level for the owner (Keycloak's rule), `[]` removes none; invalid JSON is 400. Success 204.
- Assignable (`available`): the roles of the level that the owner does not have, where "have" means effective (below), so a role reachable through a composite or a group is not offered. Effective (`composite`): the level's roles in the owner's effective set; `briefRepresentation=false` adds attributes (default true).
- Effective set: roles mapped directly to the owner; for a user also the roles mapped to each group the user belongs to and to every ancestor of those groups; for a group also the roles of its ancestors; then every child reachable through `composite_role`, level by level with a visited set, so stored cycles terminate. No implicit default role.
- Writes (`POST`, `DELETE`) run in `db::transaction` after `lock_realm(realm_id)` (return 404 when it reports the realm gone), re-reading the owner, the client and every role inside the lock. `delete_user` also takes `lock_realm` first (it needs the realm id; update its handler), because a mapping insert racing the user purge gives a foreign key 500. Group and role deletes already take it.
- Rust style, handlers and tests follow `AGENTS.md`.

## Review Focus

- Owner, client or role of another realm, a role of the wrong level (realm role on a client route, role of client B on client A's route), an id with the wrong name: 404 and nothing changes. Test: `foreign_and_mismatched_roles_are_404` in each mapping test file.
- Effective roles through composites, through groups, through parent groups, diamonds and a stored composite cycle (terminates, no hang). Tests: `effective_roles_follow_composites_and_groups`, `a_stored_cycle_does_not_hang_the_effective_list`.
- Delete semantics: partial removal, unmapped ignored, unknown role rejects the whole request, empty body removes all. Test: `removing_roles_follows_keycloaks_rules`.
- Assignable excludes roles already effective, not only direct ones. Test: `assignable_roles_exclude_effective_roles`.
- Hostile input: NUL, huge or non-string ids, 1001 entries, non-array bodies never 500. Test: `invalid_role_lists_are_400`.

---

### Task 1: Shared actions, all mappings and realm list for users

**Files:**
- Create: `src/actions/role_mappings/{mod,owner,direct,representation}.rs`, `src/http/handlers/user_role_mappings.rs`, `user_realm_role_mappings.rs`, `tests/user_role_mappings.rs`
- Modify: `src/actions/mod.rs`, `src/http/handlers/mod.rs`, `src/routes/keycloak.rs`

**Interfaces:**
- Produces: `owner::Owner { User(String), Group(String) }` (ids), `Level { Realm, Client(String) }` (client uuid); `direct::roles(realm_id: &str, owner: &Owner, level: &Level) -> Result<Vec<KeycloakRole>>`; `representation::mappings_json(realm_id, owner) -> Result<Value>`; handlers `user_role_mappings::index`, `user_realm_role_mappings::index`.
- [ ] **Step 1: Write failing tests**: `role_mapping_routes_require_a_token`, `an_admin_lists_all_mappings_of_a_user` (realm and client parts, empty parts omitted, ordering), `an_admin_lists_the_realm_roles_of_a_user` (direct only, client roles excluded), `unknown_owners_are_404` (user of another realm, NUL, unknown realm).
- [ ] **Step 2:** Run `cargo test --test user_role_mappings`. Expected: FAIL.
- [ ] **Step 3:** Implement; routes `GET /realms/{realm}/users/{user-id}/role-mappings` and `.../role-mappings/realm` (register these before `/users/{user-id}` routes if the router needs it).
- [ ] **Step 4:** Run `cargo test --test user_role_mappings`. Expected: PASS.
- [ ] **Step 5:** Commit `src tests` with message "list role mappings of users".

### Task 2: Add and remove realm roles for users

**Files:** Modify `direct.rs`, `user_realm_role_mappings.rs`, `src/actions/users/lifecycle.rs` and `src/http/handlers/users.rs` (`delete_user(realm_id, user_id)` with `lock_realm`), routes, `tests/user_role_mappings.rs`.
**Interfaces:** Produces `direct::add(realm: &Realm, owner: &Owner, level: &Level, body: &Value) -> Result<MappingOutcome>`, `direct::remove(realm, owner, level, body: Option<&Value>) -> Result<MappingOutcome>`, `MappingOutcome { Done, NotFound, Invalid(String) }`; handlers `user_realm_role_mappings::{store, destroy}`.
- [ ] **Step 1: Write failing tests**: `an_admin_adds_realm_roles_to_a_user` (204, idempotent, shows in list, id and name must match), `removing_roles_follows_keycloaks_rules`, `foreign_and_mismatched_roles_are_404` (nothing added), `invalid_role_lists_are_400`, `deleting_a_user_still_works_with_mappings` (snapshot).
- [ ] **Step 2:** Run. Expected: new tests FAIL.
- [ ] **Step 3:** Implement: transaction, `lock_realm`, re-read, validate all before any write.
- [ ] **Step 4:** Run `cargo test`. Expected: PASS.
- [ ] **Step 5:** Commit `src tests` with message "add and remove realm roles of users".

### Task 3: Assignable and effective realm roles for users

**Files:** Create `src/actions/role_mappings/effective.rs`; modify `user_realm_role_mappings.rs`, `composites.rs` (make `child_ids` `pub`), routes, `tests/user_role_mappings.rs`.
**Interfaces:** Produces `effective::roles(realm_id, owner, level) -> Result<Vec<KeycloakRole>>`, `effective::assignable(realm_id, owner, level) -> Result<Vec<KeycloakRole>>`; handlers `user_realm_role_mappings::{available, composite}` (`briefRepresentation` query, default true).
- [ ] **Step 1: Write failing tests**: `effective_roles_follow_composites_and_groups` (direct, composite child, group role, parent group role, diamond), `a_stored_cycle_does_not_hang_the_effective_list`, `assignable_roles_exclude_effective_roles`, `effective_roles_can_include_attributes`.
- [ ] **Step 2:** Run. Expected: new tests FAIL.
- [ ] **Step 3:** Implement: start set from direct rows plus group chain via `Tree::load`, then `child_ids` levels with a visited set.
- [ ] **Step 4:** Run `cargo test --test user_role_mappings`. Expected: PASS.
- [ ] **Step 5:** Commit `src tests` with message "assignable and effective realm roles of users".

### Task 4: Client roles for users

**Files:** Create `src/http/handlers/user_client_role_mappings.rs`; modify routes, `tests/user_role_mappings.rs`.
**Interfaces:** Consumes Tasks 1 to 3 with `Level::Client(uuid)`. Produces handlers `user_client_role_mappings::{index, store, destroy, available, composite}` (resolve the client with `clients::lookup::client_in_realm`).
- [ ] **Step 1: Write failing tests** (client-level copies): `an_admin_manages_client_roles_of_a_user` (list, add, remove, empty-body remove-all), `foreign_and_mismatched_roles_are_404` (client route), `client_level_assignable_and_effective_roles`, `unknown_clients_are_404`.
- [ ] **Step 2:** Run. Expected: FAIL.
- [ ] **Step 3:** Implement the five thin handlers.
- [ ] **Step 4:** Run `cargo test --test user_role_mappings`. Expected: PASS.
- [ ] **Step 5:** Commit `src tests` with message "client roles of users".

### Task 5: Group realm role mappings

**Files:** Create `src/http/handlers/group_role_mappings.rs`, `group_realm_role_mappings.rs`, `tests/group_role_mappings.rs`; modify routes.
**Interfaces:** Consumes Tasks 1 to 3 with `Owner::Group`, resolving with `groups::lookup::group_in_realm`. Produces `group_role_mappings::index` and `group_realm_role_mappings::{index, store, destroy, available, composite}`.
- [ ] **Step 1: Write failing tests**: `group_role_mapping_routes_require_a_token`, `an_admin_lists_and_changes_the_realm_roles_of_a_group`, `a_group_inherits_roles_of_its_ancestors` (effective and assignable), `foreign_and_mismatched_roles_are_404`, `deleting_a_group_still_works_with_mappings` (snapshot), `unknown_owners_are_404`.
- [ ] **Step 2:** Run. Expected: FAIL.
- [ ] **Step 3:** Implement the six thin handlers.
- [ ] **Step 4:** Run `cargo test --test group_role_mappings`. Expected: PASS.
- [ ] **Step 5:** Commit `src tests` with message "realm roles of groups".

### Task 6: Group client role mappings

**Files:** Create `src/http/handlers/group_client_role_mappings.rs`; modify routes, `tests/group_role_mappings.rs`.
**Interfaces:** Produces `group_client_role_mappings::{index, store, destroy, available, composite}`.
- [ ] **Step 1: Write failing tests**: `an_admin_manages_client_roles_of_a_group`, `foreign_and_mismatched_roles_are_404` (client route), `unknown_clients_are_404`.
- [ ] **Step 2:** Run. Expected: FAIL.
- [ ] **Step 3:** Implement.
- [ ] **Step 4:** Run `cargo test`. Expected: PASS.
- [ ] **Step 5:** Commit `src tests` with message "client roles of groups".

### Task 7: Whole-slice checks

- [ ] **Step 1:** `cargo fmt`, then `cargo clippy --all-targets`. Expected: no warnings.
- [ ] **Step 2:** `DATABASE_URL=postgres://postgres:secret@127.0.0.1/laravel cargo test`. Expected: all pass.
- [ ] **Step 3:** Amend the four mapping specs for rulings made here (404 scenarios, 400 invalid list, remove-all on empty body, assignable excludes effective). Run `npx openspec validate --specs --no-interactive`. Expected: 58 passed.
- [ ] **Step 4:** `cargo run -- route:list`. Expected: the 22 mapping routes under the `/admin` group.
- [ ] **Step 5:** Commit any formatting or spec change with message "format and specs".
