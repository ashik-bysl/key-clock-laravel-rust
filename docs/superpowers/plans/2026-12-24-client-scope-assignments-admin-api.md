# Client Scope Assignments Admin API Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** List the default and optional client scopes of a client, list the scopes still available to it, assign a scope as default or optional, and remove an assignment.

**Architecture:** One small action layer in `src/actions/client_scope_assignments/` (`representation.rs` for the summaries and the three lists, `lifecycle.rs` for assign and unassign) and three thin handler modules: `client_default_scopes` and `client_optional_scopes` (`index`, `update`, `destroy`, one per route flag) and `client_available_scopes` (`index`, the odd route in its own module). Same patterns as slices 2 to 10 (`admin_error`, `lock_realm`, re-read inside the lock).

**Tech Stack:** Laravel for Rust 0.4 (Postgres), `serde_json`. No new crates.

**Spec:** `openspec/specs/client-scope-assignments/spec.md` (7 operations). Conventions: `docs/superpowers/plans/2026-12-23-client-scopes-admin-api.md`.

## Scope

In: `GET /admin/realms/{realm}/clients/{client-uuid}/available-client-scopes`; `GET /clients/{client-uuid}/default-client-scopes`; `PUT|DELETE /clients/{client-uuid}/default-client-scopes/{clientScopeId}`; `GET /clients/{client-uuid}/optional-client-scopes`; `PUT|DELETE /clients/{client-uuid}/optional-client-scopes/{clientScopeId}`. 7 routes.

Out: the realm-wide default scope lists (`default_client_scope`), scope evaluation, creating clients with default scopes.

## Global Constraints

- Rules from slices 2 to 10 hold: `{realm}` is the realm name; errors are `{"errorMessage": "..."}` through `admin_error`; unknown realm 404 `Realm not found.`, unknown client (or one of another realm, or a NUL id) 404 `Client not found.`, unknown scope (or one of another realm, or a NUL id) 404 `Client scope not found.`; NUL or oversized ids give 404, never 500; every ordered query ends with `id`. Tests run with `DATABASE_URL=postgres://postgres:secret@127.0.0.1/laravel cargo test`.
- Storage: `client_scope_client(client_id, scope_id, default_scope)`, primary key `(client_id, scope_id)`; a scope is assigned at most once to a client, as default (`default_scope = true`) or optional (`false`). Neither column has a foreign key (both are already in `LOGICAL_REFERENCES`, so deleting a client or a scope clears its rows).
- Protocol rule: the protocol of a client is its stored protocol, `openid-connect` when it has none; a scope's protocol likewise. A scope can only be assigned to a client of the same protocol: a mismatched `PUT` is 400 `Protocol does not match the client.`. `available-client-scopes` lists only scopes of the client's protocol.
- Representation: a scope summary `{id, name, protocol, description}`, `description` left out when null, ordered `name, id`, unpaged, one query for the ids and one for the scopes. Default and optional lists return the client's scopes with that flag. Available returns the realm's scopes of the client's protocol that the client has with neither flag.
- `PUT`: 204 and no body. Assigning is idempotent. A `PUT` on one route for a scope the client has with the other flag switches the flag in place (still one row). The scope and the client must be in the realm.
- `DELETE`: 204 and no body. It removes the row only when its flag matches the route. A scope the client does not have with that flag (not assigned, or assigned with the other flag) is 404 `Client scope not assigned.` and nothing changes.
- Writes (`PUT`, `DELETE`) run in `db::transaction` after `lock_realm(realm_id)` (404 `Realm not found.` when it reports the realm gone), re-reading the client and the scope inside the lock.
- Rust style, handlers and tests follow `AGENTS.md`: one resource per handler module, standard verbs (`index`, `update`, `destroy`).

## Review Focus

- A client or scope of another realm, a scope id on the client route and the reverse, a NUL or oversized id: 404 and nothing changes, on every route. Test: `foreign_clients_and_scopes_are_404`.
- Assigning is idempotent, a `PUT` on the other route switches the flag and leaves one row, and the lists, `available` and the scope's own representation agree. Test: `assigning_is_idempotent_and_switches_the_flag`.
- The protocol rule: `PUT` 400 on a mismatch, `available` filtered, a client without a stored protocol counts as `openid-connect`. Test: `scopes_must_match_the_protocol_of_the_client`.
- `DELETE` only removes a matching flag; not assigned and wrong flag are 404 and change nothing. Test: `removing_follows_the_route_flag`.
- Deleting a scope or a client removes its assignments and nothing of others; the other client's assignment of the same scope stays when only the client goes. Test: `deleting_a_scope_or_a_client_removes_assignments`.

---

### Task 1: Read

**Files:** Create `src/actions/client_scope_assignments/{mod,representation}.rs`, `src/http/handlers/{client_default_scopes,client_optional_scopes,client_available_scopes}.rs`, `tests/client_scope_assignments.rs`. Modify `src/actions/mod.rs`, `src/http/handlers/mod.rs`, `src/routes/keycloak.rs`.
**Interfaces:**
- Produces `representation::{summaries_json(&[ClientScope]) -> Vec<Value>, assigned(client: &Client, default: bool) -> Result<Vec<ClientScope>>, available(client: &Client) -> Result<Vec<ClientScope>>}`; a private helper gives the protocol of a client or scope with the `openid-connect` default.
- Produces handlers `client_default_scopes::index`, `client_optional_scopes::index`, `client_available_scopes::index`; each resolves the realm, then the client through `clients::lookup::client_in_realm`.
- [ ] **Step 1: Write failing tests** in `tests/client_scope_assignments.rs`: `client_scope_assignment_routes_require_a_token`, `an_admin_lists_default_and_optional_scopes` (flags apart, ordered `name, id`, `description` omitted when null, an empty list, scopes of other clients and realms left out), `an_admin_lists_available_scopes` (excludes both flags, other realms and other protocols; a client without a stored protocol counts as `openid-connect`), and the read side of `foreign_clients_and_scopes_are_404` (another realm's client, a scope id on the route, `%00`, unknown realm).
- [ ] **Step 2:** Run `cargo test --test client_scope_assignments`. Expected: new tests FAIL (404 or 405).
- [ ] **Step 3:** Implement the lists with one query for the assignment ids and one for the scopes (chunked at 1000), the three handlers and their routes.
- [ ] **Step 4:** Run `cargo test --test client_scope_assignments`. Expected: PASS.
- [ ] **Step 5:** Commit `src tests` with message "read client scope assignments".

### Task 2: Assign and remove

**Files:** Create `src/actions/client_scope_assignments/lifecycle.rs`. Modify `client_default_scopes.rs`, `client_optional_scopes.rs`, `mod.rs` of the actions, routes, tests.
**Interfaces:**
- Consumes: Task 1 lookups and summaries.
- Produces `lifecycle::AssignOutcome { Done, ClientNotFound, ScopeNotFound, ProtocolMismatch, NotAssigned }`, `lifecycle::assign(realm_id, client_id, scope_id, default: bool) -> Result<AssignOutcome>` and `lifecycle::unassign(realm_id, client_id, scope_id, default: bool) -> Result<AssignOutcome>`; handlers `client_default_scopes::{update, destroy}` and `client_optional_scopes::{update, destroy}`.
- [ ] **Step 1: Write failing tests**: `an_admin_assigns_and_removes_scopes` (default and optional; 204; the lists and the scope update), `assigning_is_idempotent_and_switches_the_flag` (repeat `PUT`, switch both ways, always one row), `scopes_must_match_the_protocol_of_the_client` (`PUT` 400 `Protocol does not match the client.`, `available` filtered, `saml` client), `removing_follows_the_route_flag` (wrong flag and not assigned give 404 `Client scope not assigned.` and change nothing), the write side of `foreign_clients_and_scopes_are_404` (`PUT` and `DELETE` for another realm's client or scope, a scope id as client id and the reverse, `%00`, a 4000-character id), `deleting_a_scope_or_a_client_removes_assignments` (through the API; another client's assignment of the same scope stays when only the client goes).
- [ ] **Step 2:** Run. Expected: new tests FAIL.
- [ ] **Step 3:** Implement: transaction, `lock_realm`, re-read the client and the scope, protocol check, then update the row's flag when it exists, else insert; unassign deletes the row only when its flag matches.
- [ ] **Step 4:** Run `cargo test --test client_scope_assignments`. Expected: PASS.
- [ ] **Step 5:** Commit `src tests` with message "assign client scopes".

### Task 3: Whole-slice checks

- [ ] **Step 1:** `cargo fmt`, then `cargo clippy --all-targets`. Expected: no warnings.
- [ ] **Step 2:** `DATABASE_URL=postgres://postgres:secret@127.0.0.1/laravel cargo test`. Expected: all pass.
- [ ] **Step 3:** Amend `openspec/specs/client-scope-assignments/spec.md` for the rulings (404 unknown client or scope; 400 protocol mismatch; available filtered by protocol; `PUT` idempotent and switching; `DELETE` 404 when not assigned with that flag). Run `npx openspec validate --specs --no-interactive`. Expected: 58 passed.
- [ ] **Step 4:** `cargo run -- route:list`. Expected: 7 routes (`available-client-scopes`, `default-client-scopes`, `optional-client-scopes`) under the `/admin` group.
- [ ] **Step 5:** Commit any formatting or spec change with message "format and specs".
