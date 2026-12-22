# Realms Admin API Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The seven realm operations that need only the `realm` tables: list, create, get, update, delete, logout-all, remove one session. All sit behind the `/admin` guard from slice 1.

**Architecture:** Thin handlers in `src/http/handlers/` (`realms.rs`, `realm_logout.rs`, `realm_sessions.rs`). Logic in `src/actions/realms/` (`representation.rs`: JSON ↔ `realm` columns + `realm_attribute` rows; `lifecycle.rs`: create, delete, purge). Delete and logout-all share one `purge` that walks the Postgres foreign-key graph, because the migrations have no `ON DELETE CASCADE`.

**Tech Stack:** Laravel for Rust 0.4 (Postgres), `serde_json`. No new crates.

**Spec:** `openspec/specs/realms/spec.md` (the 7 requirements named in the Scope below). Slice 1 design: `docs/superpowers/specs/2026-12-22-admin-token-auth-design.md`.

## Scope

In: `GET /admin/realms`, `POST /admin/realms`, `GET|PUT|DELETE /admin/realms/{realm}`, `POST /admin/realms/{realm}/logout-all`, `DELETE /admin/realms/{realm}/sessions/{session}`.

Out (slice 2b, after Clients, Users, Roles and Groups exist, because each needs their representations or an outside system): `partial-export`, `partialImport`, `push-revocation`, `testSMTPConnection`, `users-management-permissions` (GET and PUT). These 6 stay unimplemented and their specs stay as written.

## Global Constraints

- Handlers follow `AGENTS.md`: lean, resource-oriented, one sub-resource module per odd verb. Tests are HTTP feature tests (`#[laravel::test]`) run with `DATABASE_URL=postgres://postgres:secret@127.0.0.1/laravel cargo test`.
- `{realm}` in every path is the realm **name**, not its id.
- Success codes: list 200, get 200, create 201 with header `Location: {APP_URL}/admin/realms/{name}` and empty body, update 204, delete 204, logout-all 200 (empty JSON object `{}`), session delete 204.
- Error body, all `/admin/realms/**` errors: `{"errorMessage":"<text>"}`. 404 for an unknown realm or session. 409 for a name already in use. 400 for a malformed or invalid body.
- Representation keys are Keycloak's camelCase names. `id` is a UUID string generated on create (the body's `id` is ignored). `realm` is the name.
- Realm name rule: non-blank, no `/`. Otherwise 400.
- The `master` realm cannot be deleted, renamed, or have its signing key removed: 400. (The guard looks it up by name; losing it locks every admin out.)
- Every new realm gets one RSA signing key (`create_signing_key`) so a login in it never returns 500.
- Nested collections in a body (`users`, `roles`, `clients`, `groups`, `components`, `identityProviders`, and every other array/object key that is not `attributes`) are ignored on create and update. They belong to slice 2b and later slices.
- "Caller lacks permission → 403" scenarios: slice 1 has a single permission level (realm role `admin` in `master`), already enforced by the guard. Tests assert 401 without a token on each route. No per-realm permission model is added.
- Secrets never in responses: no private key, no password hash.

## Representation mapping (decided here, the implementer does not choose)

Column-backed (JSON key → `realm` column): `accessCodeLifespan`→`access_code_lifespan`, `accessCodeLifespanUserAction`→`user_action_lifespan`, `accessCodeLifespanLogin`→`login_lifespan`, `accessTokenLifespan`→`access_token_lifespan`, `accessTokenLifespanForImplicitFlow`→`access_token_life_implicit`, `accountTheme`, `adminTheme`, `emailTheme`, `loginTheme`, `enabled`, `eventsEnabled`, `eventsExpiration`, `notBefore`, `passwordPolicy`, `registrationAllowed`, `registrationEmailAsUsername`→`reg_email_as_username`, `rememberMe`, `resetPasswordAllowed`, `sslRequired`, `ssoSessionIdleTimeout`→`sso_idle_timeout`, `ssoSessionMaxLifespan`→`sso_max_lifespan`, `ssoSessionIdleTimeoutRememberMe`→`sso_idle_timeout_remember_me`, `ssoSessionMaxLifespanRememberMe`→`sso_max_lifespan_remember_me`, `updateProfileOnInitialSocialLogin`→`update_profile_on_soc_login`, `verifyEmail`, `internationalizationEnabled`, `defaultLocale`, `adminEventsEnabled`, `adminEventsDetailsEnabled`, `editUsernameAllowed`, `otpPolicyInitialCounter`→`otp_policy_counter`, `otpPolicyLookAheadWindow`→`otp_policy_window`, `otpPolicyPeriod`→`otp_policy_period`, `otpPolicyDigits`→`otp_policy_digits`, `otpPolicyAlgorithm`→`otp_policy_alg`, `otpPolicyType`→`otp_policy_type`, `offlineSessionIdleTimeout`, `revokeRefreshToken`, `loginWithEmailAllowed`, `duplicateEmailsAllowed`, `refreshTokenMaxReuse`, `userManagedAccessAllowed`→`allow_user_managed_access`. Unlisted names equal the snake_case of the key.

Attribute-backed (stored as a string row in `realm_attribute`, returned with its JSON type: bool, number, or string): `displayName`, `displayNameHtml`, `bruteForceProtected`, `permanentLockout`, `failureFactor`, `maxFailureWaitSeconds`, `minimumQuickLoginWaitSeconds`, `waitIncrementSeconds`, `quickLoginCheckMilliSeconds`, `maxDeltaTimeSeconds`, `actionTokenGeneratedByAdminLifespan`, `actionTokenGeneratedByUserLifespan`, `offlineSessionMaxLifespanEnabled`, `offlineSessionMaxLifespan`, `clientSessionIdleTimeout`, `clientSessionMaxLifespan`, `organizationsEnabled`, `adminPermissionsEnabled`. Plus the free-form `attributes` object: each entry is a string row in `realm_attribute`, returned inside `attributes` (a key that collides with an attribute-backed name above is stored under that name).

Not stored in slice 2: flow bindings, `defaultRole`, `social`, WebAuthn and every other key. They are accepted and ignored.

Brief representation (`briefRepresentation=true`): `id`, `realm`, `displayName`, `displayNameHtml`, `enabled`. (My call; Keycloak's brief set is larger.)

## Review Focus

- Deleting a realm that has a client, a role, a user with a credential, a group and a session must leave no rows referring to it and must not return 500. Test: `deleting_a_realm_removes_everything_that_belongs_to_it`.
- Deleting realm A must not touch realm B's rows (cross-realm data loss). Test: `deleting_a_realm_leaves_other_realms_alone`.
- A session id from realm B sent to realm A's session path must give 404 and leave the session. Test: `a_session_of_another_realm_is_not_removed`.
- A body that is not a JSON object, an `enabled` of the wrong type, a blank name, or a name with `/` gives 400, never 500. Tests: `invalid_bodies_are_rejected`, `names_with_a_slash_or_blank_are_rejected`.
- Renaming or deleting `master` gives 400 and the admin token still works afterwards. Test: `master_cannot_be_renamed_or_deleted`.
- Attribute-backed values round-trip with their type (`bruteForceProtected: true` returns `true`, not `"true"`). Test: `attribute_backed_fields_keep_their_type`.
- Two creates with the same name at once: the unique index `realm_name_key` must produce 409, not 500. Covered by mapping a unique-violation to 409 in `create_realm`; the sequential duplicate test `a_used_name_is_a_conflict` pins the mapping.

---

### Task 1: Carry-over hardening from the slice 1 review

**Files:**
- Modify: `src/actions/auth/mod.rs`, `src/actions/auth/roles.rs`, `src/actions/auth/keys.rs`, `src/actions/auth/seed.rs`, `src/http/guards.rs`, `src/models/component_config.rs`
- Test: `tests/tokens.rs`, `tests/seed.rs`, `tests/admin_auth.rs`

**Interfaces:**
- Produces: `pub const MASTER_REALM: &str = "master";` in `src/actions/auth/mod.rs` (replaces the private `REALM` in `seed.rs` and `ADMIN_REALM` in `guards.rs`). `realm_role_names(user_id: &str) -> Result<Vec<String>>` keeps its signature but only returns roles whose `realm_id` equals the user's realm.

- [ ] **Step 1: Write failing tests**
  - `tests/admin_auth.rs::a_role_from_another_realm_does_not_make_an_admin`: create realm `other`, a `KeycloakRole` named `admin` in it, map it to a master user without the real role, get a token for that user (give them a password with `set_password`); `/admin/whoami` gives 403.
  - `tests/seed.rs::seeding_ignores_a_client_role_named_admin`: before seeding, create a client role `admin` (`client_role = true`) in the master realm; seeding still ends with the realm role `admin` mapped and the first role row count for `client_role = false` equal to 1.
  - `tests/tokens.rs::equal_priority_keys_pick_the_same_key_every_time`: create two signing keys for one realm; `active_signing_key` called twice returns the same `kid`, and it is the smaller `kid` of the two.
  - `tests/tokens.rs::component_config_values_are_not_serialized`: `serde_json::to_value(&ComponentConfig{..})` has no `value` key.
- [ ] **Step 2:** Run `DATABASE_URL=postgres://postgres:secret@127.0.0.1/laravel cargo test --test admin_auth --test seed --test tokens`. Expected: the four new tests FAIL, nothing else.
- [ ] **Step 3:** Implement. `realm_role_names` joins the user's `realm_id` and filters `client_role = false`. The seed's role lookup adds `client_role = false`. `active_signing_key` orders ties by component id ascending. `ComponentConfig.value` gets `#[serde(skip)]` (as `Credential` does for its secrets). Add `MASTER_REALM` and use it in the three places.
- [ ] **Step 4:** Run `DATABASE_URL=postgres://postgres:secret@127.0.0.1/laravel cargo test`. Expected: all pass.
- [ ] **Step 5:** Commit `src tests` with message "harden roles, key choice and secrets from slice 1 review".

### Task 2: Representation, list, and get

**Files:**
- Create: `src/actions/realms/mod.rs`, `src/actions/realms/representation.rs`, `src/http/handlers/realms.rs`, `src/http/admin_error.rs`, `tests/realms.rs`
- Modify: `src/actions/mod.rs` (`pub mod realms;`), `src/http/mod.rs`, `src/http/handlers/mod.rs`, `src/routes/keycloak.rs` (inside the `/admin` group), `openspec/specs/realms/spec.md`

**Interfaces:**
- Consumes: `MASTER_REALM` (Task 1); models `Realm`, `RealmAttribute` (create `src/models/realm_attribute.rs` for table `realm_attribute`, key `(name, realm_id)`, if it does not exist).
- Produces:
  - `representation::realm_json(realm: &Realm, brief: bool) -> laravel::Result<serde_json::Value>`
  - `lifecycle::realm_by_name(name: &str) -> laravel::Result<Option<Realm>>` (create `src/actions/realms/lifecycle.rs` here)
  - `admin_error::admin_error(status: u16, message: &str) -> laravel::Response` (JSON `{"errorMessage": message}`)
  - handlers `realms::index(Query<..>)` and `realms::show(Params<String>)`.

- [ ] **Step 1: Write failing tests** in `tests/realms.rs`. Add a local helper `admin_token(app) -> String` (seed admin, post to the token endpoint, as `tests/admin_auth.rs::token_for` does) and `create_realm_row(name)` that inserts a realm directly with `create!`.
  - `listing_realms_requires_a_token`: `GET /admin/realms` without a token → 401.
  - `an_admin_lists_every_realm`: seeded master plus realm `acme` → 200, names `["acme","master"]` in the JSON array (order by name).
  - `brief_representation_has_only_the_short_fields`: `?briefRepresentation=true` → each object has exactly keys `id`, `realm`, `displayName`, `displayNameHtml`, `enabled` (the last two names may be absent when unset: assert `id`, `realm`, `enabled` present and `accessTokenLifespan` absent).
  - `getting_a_realm_returns_its_top_level_fields`: realm with `access_token_lifespan = 300` and an attribute row `displayName = "Acme"` → 200, `realm == "acme"`, `accessTokenLifespan == 300`, `displayName == "Acme"`, no key `users`, `clients`, `roles`, `privateKey`.
  - `attribute_backed_fields_keep_their_type`: attribute rows `bruteForceProtected = "true"` and `failureFactor = "30"` → JSON `true` and `30`; a row `custom = "x"` appears under `attributes.custom`.
  - `an_unknown_realm_is_a_404`: `GET /admin/realms/nope` → 404 and `errorMessage` present.
- [ ] **Step 2:** Run `DATABASE_URL=postgres://postgres:secret@127.0.0.1/laravel cargo test --test realms`. Expected: all FAIL (404 on every route).
- [ ] **Step 3:** Implement `representation.rs` from the mapping above (one static table of `(json_key, column, kind)` and one list of attribute names; a bool/int/string `Kind`), `realm_by_name`, `admin_error`, the two handlers and their routes. `index` returns all realms ordered by name. A realm row with a null `name` is skipped. Amend `openspec/specs/realms/spec.md`: under "Delete a realm" add scenario "Master realm" (400), under "Update a realm" add "Master realm renamed" (400), under "Import a realm" add scenario "Blank or slash name" (400) and "Signing key created" (new realm has an active key).
- [ ] **Step 4:** Run `cargo test --test realms` and `npx openspec validate --specs --no-interactive`. Expected: tests pass; specs validate (58 passed, the one length warning is known).
- [ ] **Step 5:** Commit `src tests openspec` with message "list and get realms".

### Task 3: Create a realm

**Files:**
- Modify: `src/actions/realms/lifecycle.rs`, `src/actions/realms/representation.rs`, `src/http/handlers/realms.rs`, `src/routes/keycloak.rs`
- Test: `tests/realms.rs`

**Interfaces:**
- Consumes: `create_signing_key(realm_id: &str)`, `representation::realm_json`, `admin_error`.
- Produces:
  - `representation::validate(body: &serde_json::Value) -> Result<(), String>`: `Err` carries the 400 message. Checks: body is an object; each present column-backed or attribute-backed key has the right JSON type (`Kind`); `realm`, when present, is a string.
  - `representation::write(realm_id: &str, body: &serde_json::Map<String, serde_json::Value>) -> laravel::Result<()>`: writes columns and attribute rows, ignores everything else. Used by Tasks 3 and 4.
  - `lifecycle::create_realm(body: &serde_json::Map<String, serde_json::Value>) -> laravel::Result<CreateOutcome>` with `pub enum CreateOutcome { Created(Realm), NameUsed }`. Runs in one transaction: the realm row with a fresh UUID id, `write`, `create_signing_key`. A unique violation on `realm_name_key` maps to `NameUsed`.
  - handler `realms::store(request: Request)`.

- [ ] **Step 1: Write failing tests** in `tests/realms.rs`:
  - `creating_a_realm_requires_a_token`: → 401.
  - `an_admin_creates_a_realm`: body `{"realm":"acme","enabled":true,"accessTokenLifespan":300,"displayName":"Acme"}` → 201, header `Location` equals `{APP_URL}/admin/realms/acme`, empty body; a following `GET` shows the values; the realm has an active signing key (`active_signing_key(id)` is `Some`).
  - `a_new_realm_can_issue_tokens_once_it_has_a_client_and_user`: create realm via the API, add client (public, direct access grants) and a user with `set_password` directly, post to `/realms/acme/protocol/openid-connect/token` → 200 (never 500).
  - `a_used_name_is_a_conflict`: second create with the same name → 409 and still one realm of that name.
  - `invalid_bodies_are_rejected`: body `[]`, `"x"`, `{}` (no realm), `{"realm":"a","enabled":"yes"}`, `{"realm":5}` → each 400 with `errorMessage`.
  - `names_with_a_slash_or_blank_are_rejected`: `"a/b"`, `""`, `"   "` → 400, no realm created.
  - `nested_collections_are_ignored_on_create`: body with `"users":[{"username":"x"}]` and `"clients":[{"clientId":"c"}]` → 201 and no user or client rows were created.
- [ ] **Step 2:** Run `cargo test --test realms`. Expected: the 6 new tests FAIL (404/405), earlier ones pass.
- [ ] **Step 3:** Implement the signatures above; the handler parses JSON by hand (`request` body as `serde_json::Value`) so a bad body is a 400 with the Keycloak error shape instead of the framework's validation response.
- [ ] **Step 4:** Run `cargo test` (whole suite). Expected: pass.
- [ ] **Step 5:** Commit `src tests` with message "create realms".

### Task 4: Update a realm

**Files:**
- Modify: `src/http/handlers/realms.rs`, `src/routes/keycloak.rs`, `src/actions/realms/lifecycle.rs`
- Test: `tests/realms.rs`

**Interfaces:**
- Consumes: `validate`, `write`, `realm_by_name`.
- Produces: `lifecycle::rename_realm(realm_id: &str, new_name: &str) -> laravel::Result<bool>` (false = name used by another realm); handler `realms::update(Params<String>, request: Request)`.

- [ ] **Step 1: Write failing tests**:
  - `updating_a_realm_requires_a_token`: → 401.
  - `an_admin_updates_top_level_fields`: `PUT` `{"realm":"acme","accessTokenLifespan":900,"bruteForceProtected":true,"attributes":{"k":"v"}}` → 204; `GET` returns `900`, `true`, `attributes.k == "v"`.
  - `update_does_not_touch_fields_that_are_absent`: a field set earlier and omitted in the PUT keeps its value.
  - `a_rename_moves_the_realm_to_the_new_name`: `PUT /admin/realms/acme` with `{"realm":"acme2"}` → 204; `GET /admin/realms/acme2` is 200, `GET /admin/realms/acme` is 404.
  - `a_rename_to_a_used_name_is_a_conflict`: → 409, both realms unchanged.
  - `updating_an_unknown_realm_is_a_404`.
  - `master_cannot_be_renamed_or_deleted` (rename half now, delete half in Task 5): `PUT /admin/realms/master` with `{"realm":"x"}` → 400 and the same admin token still passes `GET /admin/whoami`.
  - `invalid_bodies_are_rejected` gets a PUT case: `{"enabled":"yes"}` → 400 and nothing changed.
  - `nested_collections_are_ignored_on_update`: `{"users":[...],"roles":{...}}` → 204, no rows created.
- [ ] **Step 2:** Run `cargo test --test realms`. Expected: the new tests FAIL.
- [ ] **Step 3:** Implement. Order inside the handler: find realm (404) → validate (400) → master rename check (400) → conflict check (409) → one transaction for `write` and rename.
- [ ] **Step 4:** Run `cargo test`. Expected: pass.
- [ ] **Step 5:** Commit `src tests` with message "update realms".

### Task 5: Purge and delete a realm

**Files:**
- Modify: `src/actions/realms/lifecycle.rs`, `src/http/handlers/realms.rs`, `src/routes/keycloak.rs`
- Test: `tests/realms.rs`

**Interfaces:**
- Produces: `lifecycle::purge(table: &str, column: &str, value: &str) -> laravel::Result<()>`: inside one transaction, run `SET CONSTRAINTS ALL DEFERRED`, then delete every row of `table` where `column = value` together with every row that refers to them through a foreign key, children first, found from the `pg_constraint` catalog (recursive over the FK graph with a visited set, so cycles such as `realm` ↔ `client` terminate). Table and column names come only from the catalog or from constants, never from request input. `lifecycle::delete_realm(realm_id: &str) -> laravel::Result<()>` = `purge("realm", "id", realm_id)`. Handler `realms::destroy(Params<String>)`.

- [ ] **Step 1: Write failing tests**:
  - `deleting_a_realm_requires_a_token`: → 401.
  - `deleting_a_realm_removes_everything_that_belongs_to_it`: realm `acme` with a client (with an attribute row), a realm role, a user with a credential and a role mapping, a group, a user session with a client session, a realm attribute; `DELETE` → 204; then no row in any of those tables refers to the realm id or to the deleted ids; `GET /admin/realms/acme` is 404.
  - `deleting_a_realm_leaves_other_realms_alone`: same data shape in realm `other`; after deleting `acme` every row of `other` is still there (count per table equal before and after).
  - `deleting_an_unknown_realm_is_a_404`.
  - `master_cannot_be_renamed_or_deleted` (delete half): `DELETE /admin/realms/master` → 400, master still exists, admin token still works.
- [ ] **Step 2:** Run `cargo test --test realms`. Expected: the new tests FAIL.
- [ ] **Step 3:** Implement `purge` as described and the handler (404 → master 400 → delete 204). A FK violation at commit must surface as a test failure, not be swallowed.
- [ ] **Step 4:** Run `cargo test`. Expected: pass.
- [ ] **Step 5:** Commit `src tests` with message "delete realms".

### Task 6: Log out all sessions, remove one session

**Files:**
- Create: `src/http/handlers/realm_logout.rs`, `src/http/handlers/realm_sessions.rs`
- Modify: `src/http/handlers/mod.rs`, `src/routes/keycloak.rs`
- Test: `tests/realms.rs`

**Interfaces:**
- Consumes: `purge`, `realm_by_name`. Models `UserSession` and an offline-session model (create `src/models/offline_user_session.rs` for table `offline_user_session` if absent).
- Produces: `realm_logout::store(Params<String>)` for `POST /admin/realms/{realm}/logout-all`; `realm_sessions::destroy(Params<(String, String)>, Query<..>)` for `DELETE /admin/realms/{realm}/sessions/{session}` with query `isOffline` (default false).

- [ ] **Step 1: Write failing tests**:
  - `logout_all_requires_a_token` and `removing_a_session_requires_a_token`: → 401.
  - `logout_all_removes_every_session_of_the_realm`: two sessions (one with a client session) in `acme`, one offline session, one session in `other` → 200 `{}`; `acme` has none left; `other`'s session remains.
  - `logout_all_on_an_unknown_realm_is_a_404`.
  - `an_admin_removes_one_session`: → 204, only that session gone.
  - `an_offline_session_needs_is_offline`: `DELETE …/sessions/{id}?isOffline=true` removes the offline row; without the flag the same id is 404.
  - `an_unknown_session_is_a_404`.
  - `a_session_of_another_realm_is_not_removed`: realm `acme` path with realm `other`'s session id → 404 and the session remains.
- [ ] **Step 2:** Run `cargo test --test realms`. Expected: the new tests FAIL.
- [ ] **Step 3:** Implement: logout-all calls `purge("user_session","realm_id",id)` and the same for `offline_user_session`; session delete checks the row's `realm_id` matches the path realm before `purge("user_session","id",session)`.
- [ ] **Step 4:** Run `cargo test`. Expected: pass.
- [ ] **Step 5:** Commit `src tests` with message "log out realm sessions".

### Task 7: Whole-slice checks

- [ ] **Step 1:** `cargo fmt`, then `cargo clippy --all-targets`. Expected: no warnings. If `cargo fmt` touches files outside this slice's diff, `git checkout` those files before committing.
- [ ] **Step 2:** `DATABASE_URL=postgres://postgres:secret@127.0.0.1/laravel cargo test`. Expected: all pass.
- [ ] **Step 3:** `npx openspec validate --specs --no-interactive`. Expected: 58 passed.
- [ ] **Step 4:** Run the coverage script from slice 1 (417 operations in `openapi.yaml`, each in exactly one spec). Expected: 417 present, 0 missing, 0 duplicate, extras only `GET /admin/whoami` and the token endpoint.
- [ ] **Step 5:** Run `laravel route:list` (or `cargo run -- route:list`). Expected: the seven realm routes appear, all under the `/admin` group with the `AdminTokens` guard; the 6 deferred realm operations are absent.
- [ ] **Step 6:** Commit any formatting change with message "format".
