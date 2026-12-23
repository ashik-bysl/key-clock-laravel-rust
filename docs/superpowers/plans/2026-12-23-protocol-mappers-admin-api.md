# Protocol Mappers Admin API Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** List, read, create (one or many), change and delete the protocol mappers of a client and of a client scope, with the by-protocol list, on `/clients`, `/client-scopes` and the legacy `/client-templates` alias.

**Architecture:** One action layer in `src/actions/protocol_mappers/` (`owner.rs`, `representation.rs`, `lifecycle.rs`) that works on an `Owner` (a client or a scope). Handler modules per owner, each thin: `client_protocol_mappers` and `scope_protocol_mappers` (the five standard actions), `*_protocol_mapper_batches` (`store`, the `add-models` sub-resource) and `*_protocol_mappers_by_protocol` (`index`). The scope modules are registered on both `/client-scopes` and `/client-templates`. Same patterns as slices 2 to 8 (`raw_json`, `admin_error`, `lock_realm`, `purge`).

**Tech Stack:** Laravel for Rust 0.4 (Postgres), `serde_json`. No new crates.

**Spec:** `openspec/specs/protocol-mappers-of-clients/spec.md` (7 operations) and `openspec/specs/protocol-mappers-of-client-scopes/spec.md` (14 operations). Conventions: `docs/superpowers/plans/2026-12-23-client-scopes-admin-api.md`.

## Scope

In: for the owner `clients/{client-uuid}`, `client-scopes/{client-scope-id}` and `client-templates/{client-scope-id}`: `GET|POST .../protocol-mappers/models`, `GET|PUT|DELETE .../protocol-mappers/models/{id}`, `POST .../protocol-mappers/add-models`, `GET .../protocol-mappers/protocol/{protocol}`. 7 + 7 + 7 = 21 routes, the 21 operations of the two specs.

Out: mapper templates (`protocol-mapper-types`, the realm-wide mapper catalogue), session notes, the `client_session_prot_mapper` writes.

## Global Constraints

- Rules from slices 2 to 8 hold: `{realm}` is the realm name; errors are `{"errorMessage": "..."}` through `admin_error`; unknown realm 404 `Realm not found.`; unknown owner 404 `Client not found.` or `Client scope not found.` (an owner of another realm or a NUL id counts as unknown); unknown mapper, or a mapper of another owner, 404 `Protocol mapper not found.`; values the database cannot hold give 400, never 500; bodies are read with `raw_json` (invalid JSON is 400); every ordered query ends with `id`. Tests run with `DATABASE_URL=postgres://postgres:secret@127.0.0.1/laravel cargo test`.
- Rows: `protocol_mapper(id, name, protocol, protocol_mapper_name, client_id, client_scope_id)` (exactly one of the two owner columns is set) and `protocol_mapper_config(protocol_mapper_id, name, value)`, one string per name.
- Representation: `{id, name, protocol, protocolMapper, consentRequired: false, config: {name: "value"}}`; `config` is always present. Lists are not paged, ordered `name, id`, with one query for the mappers and one for their configs. The scope representation's embedded `protocolMappers` (slice 8) uses the same code.
- Fields: `name` required on create, trimmed, 1 to 255 characters, no control characters; unique per owner, a taken name is 409 `Protocol mapper exists with same name.` (`db::is_unique_violation` is not available: there is no unique index, so the check runs under the realm lock). `protocolMapper` required on create, a string of 1 to 255 characters without control characters. `protocol` is optional and defaults to the owner's protocol (a client or scope without one counts as `openid-connect`); a value other than `openid-connect` or `saml` is 400 `Unknown protocol.`; a value that differs from the owner's protocol is 400 `Protocol does not match the owner.`. `config` is an object of at most 200 entries; names 1 to 255 characters without NUL; values strings, numbers or booleans (stored as text, at most 2048 characters, no NUL); a null, array or object value is 400. On update `config` present replaces the whole map, absent keeps it, `{}` clears it. `id`, `consentRequired` and unknown keys are ignored on writes.
- Success codes: list 200, create 201 with `Location: {APP_URL}/admin/realms/{realm}/{clients|client-scopes}/{owner-id}/protocol-mappers/models/{id}` (always `/client-scopes` for scopes, even from the alias; every segment through `escape_segment`) and an empty body, get 200, update 204, delete 204, add-models 204, by-protocol 200.
- Add-models: the body is an array of at most 100 representations (more, or a non-array, is 400); all-or-nothing: an invalid entry gives 400, a name used twice in the list or already used by the owner gives 409, and then nothing is stored; an empty array is 204.
- By protocol: lists the owner's mappers whose `protocol` equals the path value; an unknown protocol value gives 200 with `[]`.
- Delete removes the mapper and its config rows (`purge("protocol_mapper", "id", id)`); add `client_session_prot_mapper.protocol_mapper_id` → `protocol_mapper.id` to `LOGICAL_REFERENCES` in `src/actions/realms/lifecycle.rs`.
- Writes (`POST`, `PUT`, `DELETE`, add-models) run in `db::transaction` after `lock_realm(realm_id)` (404 `Realm not found.` when it reports the realm gone), re-reading the owner and the mapper inside the lock.
- Rust style, handlers and tests follow `AGENTS.md`: one resource per handler module, odd verbs in their own sub-resource module.

## Review Focus

- A mapper reached through the wrong owner (another client, a scope's id on a client route, another realm), a NUL or oversized id: 404 on GET, PUT and DELETE, nothing changes. Test: `a_mapper_of_another_owner_is_not_reachable`.
- Names: 409 on create, add-models and rename; the same name on another owner is fine; case-sensitive. Test: `names_are_unique_per_owner`.
- The protocol rule: default from the owner, `saml` on an `openid-connect` owner is 400, a client without a stored protocol counts as `openid-connect`. Test: `a_mapper_must_match_the_protocol_of_its_owner`.
- Hostile bodies, single and bulk: non-object, wrong types, huge values, 201 config entries, 101 bulk entries, NUL never 500. Test: `invalid_mappers_are_400`.
- Add-models is all-or-nothing, and config replace semantics (present replaces, absent keeps, `{}` clears). Tests: `a_bulk_create_is_all_or_nothing`, `config_is_replaced_as_a_whole`.

---

### Task 1: Read

**Files:** Create `src/actions/protocol_mappers/{mod,owner,representation}.rs`, `src/http/handlers/{client,scope}_protocol_mappers.rs`, `src/http/handlers/{client,scope}_protocol_mappers_by_protocol.rs`, `tests/protocol_mappers.rs`. Modify `src/actions/mod.rs`, `src/http/handlers/mod.rs`, `src/routes/keycloak.rs`, `src/actions/client_scopes/representation.rs` (its mapper rendering moves into the new `representation.rs` and is called from there).
**Interfaces:**
- Produces `owner::{OwnerKind::{Client, Scope}, Owner { kind, id: String, protocol: String }}`, `owner::client_owner(realm_id, id) -> Result<Option<Owner>>` and `owner::scope_owner(realm_id, id) -> Result<Option<Owner>>` (`None` for a NUL id or another realm; protocol defaults to `openid-connect`).
- Produces `representation::{mapper_json(&ProtocolMapper, config) , mappers_json(&[ProtocolMapper]) -> Result<Vec<Value>>, mappers_by_owner(kind, ids) -> Result<HashMap<String, Vec<Value>>>}` and `representation::mapper_in_owner(owner: &Owner, mapper_id: &str) -> Result<Option<ProtocolMapper>>`.
- Produces handlers `client_protocol_mappers::{index, show}`, `scope_protocol_mappers::{index, show}`, `client_protocol_mappers_by_protocol::index`, `scope_protocol_mappers_by_protocol::index`; the scope ones are registered on both `/client-scopes` and `/client-templates`.
- [ ] **Step 1: Write failing tests**: `protocol_mapper_routes_require_a_token`, `an_admin_lists_protocol_mappers` (client and scope, both scope families; ordered `name, id`, `config` always present, empty list), `an_admin_gets_a_protocol_mapper`, `a_mapper_of_another_owner_is_not_reachable` (GET side: another client, a scope id on the client route and the reverse, another realm, `%00`, 404 `Protocol mapper not found.` / owner messages), `mappers_are_listed_by_protocol` (including an unknown protocol giving `[]`), and the slice 8 scope read tests still pass.
- [ ] **Step 2:** Run `cargo test --test protocol_mappers`. Expected: new tests FAIL (404 or 405).
- [ ] **Step 3:** Implement the owner lookups, the representation (move the scope mapper rendering here, keep one query per kind, chunk at 1000), the four read handler modules and their routes.
- [ ] **Step 4:** Run `cargo test --test protocol_mappers --test client_scopes`. Expected: PASS.
- [ ] **Step 5:** Commit `src tests` with message "read protocol mappers".

### Task 2: Create and add-models

**Files:** Create `src/actions/protocol_mappers/lifecycle.rs`, `src/http/handlers/{client,scope}_protocol_mapper_batches.rs`. Modify `representation.rs` (adds `validate`), `{client,scope}_protocol_mappers.rs`, routes, tests.
**Interfaces:**
- Consumes: Task 1 `Owner`, `owner::*`.
- Produces `representation::validate(body: &Value, owner: &Owner) -> Result<(), String>` (checks every field above, including the protocol rule; `name` and `protocolMapper` required is checked by the caller for create), `lifecycle::MapperOutcome { Saved(String), NameUsed, NotFound }`, `lifecycle::create_mapper(realm_id, owner: &Owner, body: &Map) -> Result<MapperOutcome>`, `lifecycle::create_mappers(realm_id, owner, bodies: &[Map]) -> Result<MapperOutcome>` (`Saved` carries an empty string), and handlers `*_protocol_mappers::store`, `*_protocol_mapper_batches::store`.
- [ ] **Step 1: Write failing tests**: `an_admin_creates_a_protocol_mapper` (client, scope, alias; 201, `Location` percent-encoded and followable, config stored as text, default protocol from the owner, `id` in the body ignored), `names_are_unique_per_owner` (create and add-models sides), `a_mapper_must_match_the_protocol_of_its_owner`, `invalid_mappers_are_400` (single, 26 or more hostile bodies, plus bulk: non-array, 101 entries, an invalid entry), `a_bulk_create_is_all_or_nothing`, `a_bulk_create_adds_every_mapper` (204, empty array 204), unknown owner 404 for every owner kind.
- [ ] **Step 2:** Run. Expected: new tests FAIL.
- [ ] **Step 3:** Implement: transaction, `lock_realm`, re-read the owner, name check per owner (and inside the list), insert the mapper and its config rows; `Location` built in the handler with `escape_segment` on each segment.
- [ ] **Step 4:** Run `cargo test --test protocol_mappers`. Expected: PASS.
- [ ] **Step 5:** Commit `src tests` with message "create protocol mappers".

### Task 3: Update and delete

**Files:** Modify `lifecycle.rs`, `{client,scope}_protocol_mappers.rs`, routes, `src/actions/realms/lifecycle.rs` (one `LOGICAL_REFERENCES` entry), tests.
**Interfaces:**
- Consumes: Task 2 `validate`, `MapperOutcome`.
- Produces `lifecycle::update_mapper(realm_id, owner: &Owner, mapper_id: &str, body: &Map) -> Result<MapperOutcome>` (`NotFound` when the mapper or owner is gone inside the lock; a rename to a taken name is `NameUsed`, to its own name is fine) and `lifecycle::delete_mapper(realm_id, owner: &Owner, mapper_id: &str) -> Result<bool>`; handlers `*_protocol_mappers::{update, destroy}`.
- [ ] **Step 1: Write failing tests**: `an_admin_updates_a_protocol_mapper` (name, `protocolMapper`, protocol equal to the owner's; 204; client, scope, alias), `config_is_replaced_as_a_whole`, `names_are_unique_per_owner` (rename side), `a_mapper_of_another_owner_is_not_reachable` (PUT and DELETE side, then the row is unchanged), `invalid_mappers_are_400` (update side), `an_admin_deletes_a_protocol_mapper` (204, then 404, alias too), `deleting_a_mapper_removes_its_rows` (mapper, config, a `client_session_prot_mapper` row; a second mapper's rows stay; deleting a client or a scope still works).
- [ ] **Step 2:** Run. Expected: FAIL.
- [ ] **Step 3:** Implement: transaction, `lock_realm`, re-read owner and mapper, name check excluding itself, update only the present keys, config replaced as a whole; delete with `purge("protocol_mapper", "id", id)`.
- [ ] **Step 4:** Run `cargo test --test protocol_mappers`. Expected: PASS. Mutation check: remove the new `LOGICAL_REFERENCES` entry; `deleting_a_mapper_removes_its_rows` must fail.
- [ ] **Step 5:** Commit `src tests` with message "update and delete protocol mappers".

### Task 4: Whole-slice checks

- [ ] **Step 1:** `cargo fmt`, then `cargo clippy --all-targets`. Expected: no warnings.
- [ ] **Step 2:** `DATABASE_URL=postgres://postgres:secret@127.0.0.1/laravel cargo test`. Expected: all pass.
- [ ] **Step 3:** Amend `openspec/specs/protocol-mappers-of-clients/spec.md` and `protocol-mappers-of-client-scopes/spec.md` for the rulings (404 unknown owner or mapper, 400 invalid body and protocol rule, 409 text, add-models 400 and 409, update 409). Run `npx openspec validate --specs --no-interactive`. Expected: 58 passed.
- [ ] **Step 4:** `cargo run -- route:list`. Expected: 21 protocol-mapper routes under the `/admin` group (`clients`, `client-scopes`, `client-templates`).
- [ ] **Step 5:** Commit any formatting or spec change with message "format and specs".
