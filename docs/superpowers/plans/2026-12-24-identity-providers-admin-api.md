# Identity Providers Admin API Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** List, read, create, update and delete the identity providers of a realm, and manage the mappers of a provider.

**Architecture:** An action layer in `src/actions/identity_providers/` (`representation.rs` for JSON, validation and secret masking; `lifecycle.rs` for create, update, delete; `mappers.rs` for the mapper side) and handler modules `identity_providers` (`index`, `show`, `store`, `update`, `destroy`), `identity_provider_mappers` (`index`, `show`, `store`, `update`, `destroy`) and `identity_provider_mapper_types` (`index`, the odd route in its own module). Same patterns as slices 2 to 11 (`admin_error`, `lock_realm`, re-read inside the lock, key-value config like protocol mappers).

**Tech Stack:** Laravel for Rust 0.4 (Postgres), `serde_json`. No new crates.

**Spec:** `openspec/specs/identity-providers/spec.md` and `openspec/specs/identity-provider-mappers/spec.md`. Conventions: `docs/superpowers/plans/2026-12-23-protocol-mappers-admin-api.md`.

## Scope

In (12 routes), all under `/admin/realms/{realm}/identity-provider`:
- `GET|POST /instances`, `GET|PUT|DELETE /instances/{alias}`
- `GET|POST /instances/{alias}/mappers`, `GET|PUT|DELETE /instances/{alias}/mappers/{id}`
- `GET /instances/{alias}/mapper-types`

Out (6 routes, recorded in the spec as not built): `POST /import-config`, `GET /instances/{alias}/export`, `GET /instances/{alias}/reload-keys`, `GET /providers/{provider_id}`, `POST /upload-certificate`, `GET|PUT /instances/{alias}/management/permissions`. They need outbound calls, certificates or fine-grained permissions, and a fake would pretend to be real. The organization link (`organization-identity-providers`) is also out.

## Global Constraints

- Rules from slices 2 to 11 hold: `{realm}` is the realm name; errors are `{"errorMessage": "..."}` through `admin_error`; unknown realm 404 `Realm not found.`; unknown provider (alias of another realm, NUL, oversized) 404 `Identity provider not found.`; unknown mapper (or a mapper of another provider or realm) 404 `Identity provider mapper not found.`; NUL or oversized ids and aliases give 404 or 400, never 500; every ordered or paged query ends with `id` (here `internal_id`). Tests run with `DATABASE_URL=postgres://postgres:secret@127.0.0.1/laravel cargo test`.
- Storage: `identity_provider(internal_id, enabled, provider_alias, provider_id, store_token, authenticate_by_default, realm_id, add_token_role, trust_email, first_broker_login_flow_id, post_broker_login_flow_id, provider_display_name, link_only)` with unique `(provider_alias, realm_id)`; `identity_provider_config(identity_provider_id, name, value)`; `identity_provider_mapper(id, name, idp_alias, idp_mapper_name, realm_id)`; `idp_mapper_config(idp_mapper_id, name, value)`; user links in `federated_identity(identity_provider, realm_id, federated_user_id, federated_username, token, user_id)`, keyed by alias and realm. Config tables have real foreign keys to their owner.
- Provider representation: `{alias, displayName, internalId, providerId, enabled, trustEmail, storeToken, addReadTokenRoleOnCreate, authenticateByDefault, linkOnly, config}`; `displayName` left out when null. `config` is a map of string values; a request value that is not a string, number or boolean is 400, numbers and booleans are stored as text. At most 200 entries, key length 1 to 255. The flow alias fields are not stored or returned in this slice.
- Secrets: any config key whose lower-case name contains `secret` is returned as `**********`. A `PUT` that sends `**********` for such a key keeps the stored value; any other value replaces it. The brief list (`briefRepresentation` true, the default) leaves `config` out.
- Provider types: `providerId` is required and must be one of `oidc`, `keycloak-oidc`, `saml`, `github`, `google`, `facebook`, `microsoft`, `twitter`, `gitlab`, `bitbucket`, `linkedin`, `stackoverflow`, `instagram`, `paypal`, `openshift-v3`, `openshift-v4`; else 400 `Unknown identity provider type.`. `providerId` cannot change on `PUT` (400 `The provider type cannot be changed.`).
- `alias` is required on create, 1 to 255 characters, without `/`; the same alias in the same realm is 409 `Identity provider already exists.`. On `PUT` the body alias may differ: it renames the provider, moving `idp_alias` of its mappers and `identity_provider` of its user links (same realm only); a new alias in use by another provider is 409 and nothing changes.
- `POST` provider: 201, empty body, `Location` header `.../identity-provider/instances/{alias}` with the alias percent-encoded (`escape_segment`). `PUT`: 204. `DELETE`: 204 (the spec said 200; every other delete here is 204, and the spec is amended).
- Delete removes the provider, its config, its mappers with their config, and the user links of that alias in that realm, in one transaction after `lock_realm`. Nothing of other realms or other providers changes.
- Writes (`POST`, `PUT`, `DELETE` of providers and mappers) run in `db::transaction` after `lock_realm(realm_id)` (404 `Realm not found.` when it reports the realm gone), re-reading the provider (and the mapper) inside the lock. Checks come before the first write: returning `Ok(outcome)` from inside a transaction commits partial work.
- List: `search` matches the alias as a case-insensitive substring, `type` matches `providerId` exactly, `first` (default 0) and `max` (default 100, at most 1000) page after ordering by `provider_alias, internal_id`; a negative or non-numeric `first` or `max` is 400. `capability` and `realmOnly` are accepted and ignored.
- Mapper representation: `{id, name, identityProviderAlias, identityProviderMapper, config}`; `config` values are strings with the same limits. `name` and `identityProviderMapper` are required; `identityProviderMapper` must be a type of the provider (below) else 400 `Unknown identity provider mapper type.`; the name must be unique within the provider, else 409 `Identity provider mapper already exists.`. `POST` mapper: 201 with `Location` and the created mapper's id in the path (Keycloak behaviour; the spec said 200 with a body and is amended); `PUT` mapper: 204, replaces name, type and the whole config; `DELETE` mapper: 204. `identityProviderAlias` in a body is ignored; the path alias rules.
- Mapper types per provider, `GET .../mapper-types`: an object keyed by type id with `{id, name, category, helpText, properties: []}`. oidc, keycloak-oidc and the social providers: `hardcoded-attribute-idp-mapper`, `hardcoded-role-idp-mapper`, `hardcoded-user-session-attribute-idp-mapper`, `oidc-user-attribute-idp-mapper`, `oidc-role-idp-mapper`, `oidc-username-idp-mapper`. saml: the three hardcoded ones plus `saml-user-attribute-idp-mapper`, `saml-role-idp-mapper`, `saml-username-idp-mapper`. A static table in `mappers.rs`; the names are the ids.
- Rust style, handlers and tests follow `AGENTS.md`: one resource per handler module, standard verbs.

## Review Focus

- A provider, mapper or alias of another realm; a mapper id under the wrong alias; NUL, oversized or percent-encoded aliases (`a b`, `a%2Fb`, non-ASCII): 404 or 400, never 500, and nothing changes; `Location` is percent-encoded. Test: `foreign_and_odd_aliases_are_404_and_encoded`.
- Secrets never leave: a `clientSecret` is masked in get, list (full) and after update; `PUT` with the mask keeps the old value, with a new value replaces it; an unrelated key containing `secret` is masked too. Test: `secrets_are_masked_and_kept`.
- Rename on `PUT` moves mappers and user links of that alias in this realm only, leaves the same alias of another realm alone, and a taken alias is 409 with nothing changed (mapper rows, links, provider). Test: `renaming_a_provider_moves_its_mappers_and_links`.
- Delete removes config, mappers (with config) and links, takes nothing of another realm or provider, and a realm delete clears the provider tables. Test: `deleting_a_provider_removes_its_mappers_and_links`.
- Hostile input: non-object bodies, non-string config values, 201 entries, a 300-character alias or key, `providerId` unknown or changed, mapper name taken or type foreign to the provider: 400 or 409, never 500, nothing partial. Test: `invalid_providers_and_mappers_are_400`.

---

### Task 1: Read providers

**Files:** Create `src/actions/identity_providers/{mod,representation}.rs`, `src/http/handlers/identity_providers.rs`, `tests/identity_providers.rs`. Modify `src/actions/mod.rs`, `src/http/handlers/mod.rs`, `src/routes/keycloak.rs`.
**Interfaces:**
- Produces `representation::{provider_in_realm(realm_id, alias) -> Result<Option<IdentityProvider>>, provider_json(&IdentityProvider, brief: bool) -> Result<Value>, providers_json(&[IdentityProvider], brief: bool) -> Result<Vec<Value>>, config_of(provider_id) -> Result<Map<String, Value>>, MASK}`; handlers `identity_providers::{index, show}`; the realm is resolved through `realm_by_name`.
- [ ] **Step 1: Write failing tests** in `tests/identity_providers.rs`: `identity_provider_routes_require_a_token`, `an_admin_lists_identity_providers` (ordered `alias, internal_id`, `search`, `type`, `first` and `max` paging, `briefRepresentation=false` adds `config`, brief leaves it out, an empty list, another realm's providers left out, bad `first` or `max` is 400), `an_admin_gets_an_identity_provider` (all fields, `displayName` left out when null, `clientSecret` masked), and the read side of `foreign_and_odd_aliases_are_404_and_encoded` (another realm's alias, `%00`, a 4000-character alias, unknown realm).
- [ ] **Step 2:** Run `cargo test --test identity_providers`. Expected: new tests FAIL (404).
- [ ] **Step 3:** Implement the two handlers with one query for the page and one for the configs of the page (chunked at 1000), and the routes.
- [ ] **Step 4:** Run `cargo test --test identity_providers`. Expected: PASS.
- [ ] **Step 5:** Commit `src tests` with message "read identity providers".

### Task 2: Create, update and delete providers

**Files:** Create `src/actions/identity_providers/lifecycle.rs`. Modify `identity_providers.rs` handlers, `representation.rs` (validation), `mod.rs`, routes, tests.
**Interfaces:**
- Consumes: Task 1 lookups and JSON.
- Produces `representation::validate_provider(body: &Value, stored_type: Option<&str>) -> Result<ProviderInput, String>`; `lifecycle::ProviderOutcome { Saved(String), AliasUsed, NotFound }` and `lifecycle::{create_provider, update_provider, delete_provider}`; handlers `identity_providers::{store, update, destroy}`.
- [ ] **Step 1: Write failing tests**: `an_admin_creates_an_identity_provider` (201, empty body, `Location`, defaults, config stored as text), `secrets_are_masked_and_kept`, `updating_an_identity_provider_replaces_its_config` (204, whole config replaced, flags updated), `renaming_a_provider_moves_its_mappers_and_links`, `deleting_a_provider_removes_its_mappers_and_links` (also checks the same alias in another realm, and that a realm delete clears the tables), `invalid_providers_and_mappers_are_400` (the provider half: bad bodies, 201 config entries, long alias or key, unknown or changed type, taken alias 409 on create and on rename with nothing changed), the write side of `foreign_and_odd_aliases_are_404_and_encoded`, and a 401 check on every write.
- [ ] **Step 2:** Run. Expected: new tests FAIL.
- [ ] **Step 3:** Implement: validate before the lock, then transaction, `lock_realm`, re-read, alias check, writes (config replace is delete-then-insert), rename moves mapper and link rows, delete removes children first.
- [ ] **Step 4:** Run `cargo test --test identity_providers`. Expected: PASS.
- [ ] **Step 5:** Commit `src tests` with message "write identity providers".

### Task 3: Mappers

**Files:** Create `src/actions/identity_providers/mappers.rs`, `src/http/handlers/{identity_provider_mappers,identity_provider_mapper_types}.rs`. Modify `mod.rs` files, routes, tests.
**Interfaces:**
- Consumes: `provider_in_realm`, `lock_realm`.
- Produces `mappers::{mapper_types(provider_id: &str) -> Value, create_mapper, update_mapper, delete_mapper, mapper_json}` with `MapperOutcome { Saved(String), NameUsed, NotFound }`; handlers `identity_provider_mappers::{index, show, store, update, destroy}` and `identity_provider_mapper_types::index`.
- [ ] **Step 1: Write failing tests**: `an_admin_manages_identity_provider_mappers` (create 201 with `Location`, list ordered `name, id`, get, update 204 replaces config, delete 204, an empty list), `mapper_types_follow_the_provider_type` (oidc, saml and a social provider), `invalid_providers_and_mappers_are_400` (the mapper half: bad body, non-string config, unknown type, a type of the other family, taken name 409, a name taken on update), `mappers_of_other_providers_and_realms_are_404` (a mapper id under the wrong alias, another realm, `%00`), 401 on every mapper route.
- [ ] **Step 2:** Run. Expected: new tests FAIL.
- [ ] **Step 3:** Implement with the same transaction pattern; the mapper lookup is by id, provider alias and realm.
- [ ] **Step 4:** Run `cargo test --test identity_providers`. Expected: PASS.
- [ ] **Step 5:** Commit `src tests` with message "manage identity provider mappers".

### Task 4: Whole-slice checks

- [ ] **Step 1:** `cargo fmt`, then `cargo clippy --all-targets`. Expected: no warnings.
- [ ] **Step 2:** `DATABASE_URL=postgres://postgres:secret@127.0.0.1/laravel cargo test`. Expected: all pass.
- [ ] **Step 3:** Amend both specs for the rulings (delete 204; mapper create 201; 404 and 409 and 400 cases; masking; rename; delete cascade; provider types; mapper types; list filters and defaults) and mark the six routes not built with the reason. Run `npx openspec validate --specs --no-interactive`. Expected: 58 passed.
- [ ] **Step 4:** `cargo run -- route:list`. Expected: 12 routes under `/identity-provider`.
- [ ] **Step 5:** Commit any formatting or spec change with message "format and specs".
