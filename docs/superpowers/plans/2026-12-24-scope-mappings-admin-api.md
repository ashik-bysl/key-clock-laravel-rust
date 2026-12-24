# Scope Mappings Admin API Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Map realm roles and client roles to the scope of a client and of a client scope: list all mappings, list, add and remove per level, list assignable roles, list effective roles, on `/clients`, `/client-scopes` and the legacy `/client-templates` alias.

**Architecture:** No new action layer. The role mappings layer of slice 7 (`src/actions/role_mappings/`) works on an `Owner` and a `Level`; this slice adds two owners, `Owner::Client` (table `scope_mapping`, column `client_id`) and `Owner::Scope` (table `client_scope_role_mapping`, column `scope_id`), so `direct`, `effective` and `representation` serve them unchanged. Six thin handler modules, one per owner kind and sub-resource, named after the specs: `scope_mappings_of_clients`, `realm_role_scope_mappings_of_clients`, `client_role_scope_mappings_of_clients` and the same three `..._of_client_scopes` (registered on both `/client-scopes` and `/client-templates`). The helpers the user and group modules share (`BriefQuery`, `delete_body`, `outcome_response`) move out of `user_realm_role_mappings.rs` into `src/http/role_mapping_support.rs` so no handler imports from a sibling resource.

**Tech Stack:** Laravel for Rust 0.4 (Postgres), `serde_json`. No new crates.

**Spec:** `openspec/specs/scope-mappings-of-clients/spec.md` (11 operations) and `openspec/specs/scope-mappings-of-client-scopes/spec.md` (22 operations). Conventions: `docs/superpowers/plans/2026-12-23-role-mappings-admin-api.md`.

## Scope

In: for the owners `clients/{client-uuid}`, `client-scopes/{client-scope-id}` and `client-templates/{client-scope-id}`: `GET .../scope-mappings`; `GET|POST|DELETE .../scope-mappings/realm`, `GET .../realm/available`, `GET .../realm/composite`; `GET|POST|DELETE .../scope-mappings/clients/{client}`, `GET .../clients/{client}/available`, `GET .../clients/{client}/composite`. `{client}` is the uuid of the client whose roles are mapped (`client.id`). 11 + 11 + 11 = 33 routes, the 33 operations of the two specs.

Out: scope evaluation, default and optional scope assignments (`client-scope-assignments`), the `full_scope_allowed` flag.

## Global Constraints

- Rules from slices 2 to 9 hold: `{realm}` is the realm name; errors are `{"errorMessage": "..."}` through `admin_error`; unknown realm 404 `Realm not found.`, unknown owner 404 `Client not found.` or `Client scope not found.`, unknown `{client}` 404 `Client not found.`, unknown role 404 `Role not found.`; NUL or oversized ids give 404 or 400, never 500; bodies are read with `raw_json`; every ordered query ends with `id`. Tests run with `DATABASE_URL=postgres://postgres:secret@127.0.0.1/laravel cargo test`.
- Tables: clients `scope_mapping(client_id, role_id)`, scopes `client_scope_role_mapping(scope_id, role_id)`. Owners and `{client}` of another realm are 404 on every route. The mappings of a client and of a scope never mix.
- Levels, representation, add, remove and assignable follow slice 7 exactly (see its plan): realm level is the roles with `client_role = false` of the realm, client level is the roles of `{client}`; roles are brief `RoleRepresentation` ordered `name, id`, unpaged; `GET .../scope-mappings` returns `{"realmMappings": [...], "clientMappings": {"<clientId>": {"id", "client", "mappings": [...]}}}` for direct mappings with empty parts omitted; add and remove take an array of at most 1000 `{id, name}` (a role must exist at that level with that id and name, else 404 `Role not found.` and nothing changes; adding a mapped role is a no-op; an absent body on DELETE removes every direct mapping of that level; `[]` removes none; invalid JSON, a non-array and a multipart DELETE body are 400); success 204; `briefRepresentation=false` adds attributes on `available` and `composite`.
- Effective set (`composite`) and assignable (`available`): the roles mapped directly to the owner, plus every role reachable through `composite_role` (level by level with a visited set, so stored cycles end). A client or a scope has no groups, so nothing is inherited from groups, and there is no implicit default role. `composite` lists the level's roles in that set; `available` lists the level's roles outside it.
- Writes (`POST`, `DELETE`) run in `db::transaction` after `lock_realm(realm_id)` (404 when it reports the realm gone), re-reading the owner, `{client}` and every role inside the lock (`direct::lock_and_check` does this and gains the two owners). `delete_client` and `delete_scope` already take `lock_realm`. Deleting a role already clears both tables (`LOGICAL_REFERENCES`), deleting a client or a scope clears its rows through real foreign keys.
- Rust style, handlers and tests follow `AGENTS.md`: one resource per handler module.

## Review Focus

- Owner, `{client}` or role of another realm, a role of the wrong level (realm role on a client route, role of client B on client A's route), an id with the wrong name, a scope id on a client route and the reverse: 404 and nothing changes. Test: `foreign_and_mismatched_roles_are_404` (per owner kind).
- Effective roles through composites, diamonds and a stored cycle (terminates, no hang), and no group inheritance. Test: `effective_scope_roles_follow_composites`.
- Delete semantics: partial removal, unmapped ignored, unknown role rejects the whole request, empty body removes all, multipart body is 400. Test: `removing_scope_roles_follows_keycloaks_rules`.
- Mappings of a client and of a scope stay apart, and deleting a client, a scope or a role removes their mapping rows and nothing of others. Tests: `client_and_scope_mappings_stay_apart`, `deleting_an_owner_or_a_role_removes_scope_mappings`.
- Hostile input: NUL, huge or non-string ids, 1001 entries, non-array bodies never 500. Test: `invalid_role_lists_are_400`.

---

### Task 1: Owners and reads

**Files:** Create `src/http/role_mapping_support.rs`, `src/http/handlers/{scope_mappings_of_clients,scope_mappings_of_client_scopes,realm_role_scope_mappings_of_clients,realm_role_scope_mappings_of_client_scopes,client_role_scope_mappings_of_clients,client_role_scope_mappings_of_client_scopes}.rs`, `tests/scope_mappings.rs`. Modify `src/http/mod.rs`, `src/http/handlers/mod.rs`, `src/routes/keycloak.rs`, `src/actions/role_mappings/{owner,direct,effective}.rs`, and the four user and group role mapping handler modules (imports only).
**Interfaces:**
- Produces `Owner::{Client(String), Scope(String)}` with `table()`, `column()`, `id()` extended and `missing() -> &'static str` (`"Client not found."`, `"Client scope not found."`, plus the user and group messages `direct::lock_and_check` already uses); `owner::client_owner(realm_id, id) -> Result<Option<Owner>>` and `owner::scope_owner(realm_id, id) -> Result<Option<Owner>>` (`None` for a NUL id or another realm).
- `effective::group_chain` returns an empty chain for the two new owners; `direct::insert` and `direct::lock_and_check` handle them (the write side is exercised in Tasks 2 and 3).
- Produces `role_mapping_support::{BriefQuery, delete_body, outcome_response}` (moved, unchanged).
- Produces the read handlers `scope_mappings_of_*::index`, `realm_role_scope_mappings_of_*::{index, available, composite}`, `client_role_scope_mappings_of_*::{index, available, composite}`; the scope ones are registered on both `/client-scopes` and `/client-templates`.
- [ ] **Step 1: Write failing tests** in `tests/scope_mappings.rs`: `scope_mapping_routes_require_a_token`, `an_admin_lists_scope_mappings` (all three families; `{}` when none, realm and client parts, ordered), `an_admin_lists_scope_roles_per_level` (realm and client level), `effective_scope_roles_follow_composites` (composite and available, brief and `briefRepresentation=false`, diamond, stored cycle, no group inheritance), `client_and_scope_mappings_stay_apart`, and the read side of `foreign_and_mismatched_roles_are_404` (another realm, scope id on a client route and the reverse, `%00`, unknown `{client}`).
- [ ] **Step 2:** Run `cargo test --test scope_mappings`. Expected: new tests FAIL (404 or 405). The moved helpers must leave `cargo test --test user_role_mappings --test group_role_mappings` green.
- [ ] **Step 3:** Implement the owners, the helper move and the seven read handlers per owner kind, and their routes.
- [ ] **Step 4:** Run `cargo test --test scope_mappings --test user_role_mappings --test group_role_mappings`. Expected: PASS.
- [ ] **Step 5:** Commit `src tests` with message "read scope mappings".

### Task 2: Realm role add and remove

**Files:** Modify `realm_role_scope_mappings_of_{clients,client_scopes}.rs`, routes, tests.
**Interfaces:**
- Consumes: Task 1 owners, `direct::{add, remove}`, `role_mapping_support::{delete_body, outcome_response}`.
- Produces handlers `realm_role_scope_mappings_of_*::{store, destroy}`.
- [ ] **Step 1: Write failing tests**: `an_admin_maps_realm_roles_to_a_scope` (client, scope, alias; 204; duplicate add is a no-op; the list and `available` change), `removing_scope_roles_follows_keycloaks_rules` (realm side: partial removal, unmapped ignored, unknown role rejects all, no body removes all, `[]` removes none, multipart 400), `foreign_and_mismatched_roles_are_404` (write side: a client role on the realm route, a role of another realm, a wrong name; nothing is added), `invalid_role_lists_are_400` (realm side, 1001 entries, non-array, NUL ids, non-string ids).
- [ ] **Step 2:** Run. Expected: new tests FAIL.
- [ ] **Step 3:** Implement `store` and `destroy` as in `user_realm_role_mappings`, with `Owner::Client` or `Owner::Scope` resolved by the owner lookups.
- [ ] **Step 4:** Run `cargo test --test scope_mappings`. Expected: PASS.
- [ ] **Step 5:** Commit `src tests` with message "map realm roles to scopes".

### Task 3: Client role add and remove

**Files:** Modify `client_role_scope_mappings_of_{clients,client_scopes}.rs`, routes, tests.
**Interfaces:**
- Consumes: Task 1 owners, Task 2 patterns.
- Produces handlers `client_role_scope_mappings_of_*::{store, destroy}`.
- [ ] **Step 1: Write failing tests**: `an_admin_maps_client_roles_to_a_scope` (client, scope, alias), `removing_scope_roles_follows_keycloaks_rules` (client side, including a no-body DELETE that leaves the other client's mappings and the realm level alone), `foreign_and_mismatched_roles_are_404` (client side: role of client B on client A's route, a realm role, another realm's client), `invalid_role_lists_are_400` (client side), `deleting_an_owner_or_a_role_removes_scope_mappings` (deleting a client, a scope and a role through the API; counts of `scope_mapping` and `client_scope_role_mapping` rows before and after; another owner's rows stay).
- [ ] **Step 2:** Run. Expected: new tests FAIL.
- [ ] **Step 3:** Implement `store` and `destroy`, mirroring Task 2 with `Level::Client(uuid)`.
- [ ] **Step 4:** Run `cargo test --test scope_mappings`. Expected: PASS.
- [ ] **Step 5:** Commit `src tests` with message "map client roles to scopes".

### Task 4: Whole-slice checks

- [ ] **Step 1:** `cargo fmt`, then `cargo clippy --all-targets`. Expected: no warnings.
- [ ] **Step 2:** `DATABASE_URL=postgres://postgres:secret@127.0.0.1/laravel cargo test`. Expected: all pass.
- [ ] **Step 3:** Amend `openspec/specs/scope-mappings-of-clients/spec.md` and `scope-mappings-of-client-scopes/spec.md` for the rulings (404 unknown owner, `{client}` or role; 400 invalid or multipart body; composite and available follow composites without groups; add is idempotent). Run `npx openspec validate --specs --no-interactive`. Expected: 58 passed.
- [ ] **Step 4:** `cargo run -- route:list`. Expected: 33 scope-mapping routes under the `/admin` group (`clients`, `client-scopes`, `client-templates`).
- [ ] **Step 5:** Commit any formatting or spec change with message "format and specs".
