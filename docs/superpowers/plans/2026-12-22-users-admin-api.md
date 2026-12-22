# Users Admin API Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The seven `users` operations (list, count, create, get, update, delete, unmanaged attributes) plus `reset-password`, so an admin can make a user who can then log in through the slice 1 token endpoint.

**Architecture:** Thin handlers in `src/http/handlers/` (`users.rs`, `user_unmanaged_attributes.rs`, `user_password.rs`). Logic in `src/actions/users/` (`representation.rs`: JSON ↔ `user_entity` + `user_attribute`; `lookup.rs`: realm and user lookups; `search.rs`: list and count filters; `lifecycle.rs`: create, update, delete) and `src/actions/auth/password_policy.rs`. Same patterns as slice 2 (`src/actions/realms/`, `src/http/handlers/realms.rs`).

**Tech Stack:** Laravel for Rust 0.4 (Postgres), `serde_json`. No new crates.

**Stacked on:** branch `realms-admin-api` (slice 2, not merged to master yet). Reuses `admin_error`, `realm_by_name`, `purge`, `purge_sessions`-style helpers.

**Spec:** `openspec/specs/users/spec.md` (all 7 requirements) and the `reset-password` requirement of `openspec/specs/user-credentials/spec.md`. Slice 2 plan `docs/superpowers/plans/2026-12-22-realms-admin-api.md` has the conventions.

## Scope

In: `GET|POST /admin/realms/{realm}/users`, `GET /admin/realms/{realm}/users/count`, `GET|PUT|DELETE /admin/realms/{realm}/users/{user-id}`, `GET /admin/realms/{realm}/users/{user-id}/unmanagedAttributes`, `PUT /admin/realms/{realm}/users/{user-id}/reset-password`.

Out (later slices): the other 10 `user-credentials` operations (email actions, credential list and ordering), `user-role-mappings`, `user-client-role-mappings`, `user-sessions-and-links`, `user-profile`, and `userProfileMetadata`.

## Global Constraints

- Rules from slice 2 hold: `{realm}` is the realm name; errors are `{"errorMessage": "..."}` through `admin_error`; unknown realm 404 `Realm not found.`; strings the database cannot hold (over 255 characters, NUL) give 400, never 500; `master` rules unchanged. Tests run with `DATABASE_URL=postgres://postgres:secret@127.0.0.1/laravel cargo test`.
- `{user-id}` is the user's `id` (UUID string). A user of another realm is 404 `User not found.` on every route, never readable or changeable through the wrong realm.
- Success codes: list 200, count 200 (JSON number as the body), create 201 with header `Location: {APP_URL}/admin/realms/{realm}/users/{id}` and empty body, get 200, update 204, delete 204, unmanagedAttributes 200, reset-password 204.
- Username: required on create, trimmed, stored lowercase, 1 to 255 characters, no control characters. Email: stored lowercase, max 255, must contain exactly one `@` with text on both sides. Unique per realm by `(realm_id, username)` and `(realm_id, email_constraint)`. `email_constraint` is the email while `realm.duplicate_emails_allowed` is false, otherwise a fresh UUID; a user with no email always gets a fresh UUID. A taken username or email gives 409. Use `db::is_unique_violation(&error)` for the race, not error text.
- Representation keys: `id`, `username`, `email`, `emailVerified`, `enabled`, `firstName`, `lastName`, `createdTimestamp` (milliseconds since epoch, set on create, read-only), `notBefore`, `attributes` (object, name → array of strings, from `user_attribute`). `federationLink`, `serviceAccountClientId` and every other key are ignored on write and omitted on read. Nested keys (`credentials` aside, see Task 3), `realmRoles`, `groups`, `clientRoles`, `requiredActions`, `federatedIdentities`, `access`, `totp` are ignored on write.
- Brief representation (`briefRepresentation=true`): `id`, `username`, `email`, `firstName`, `lastName`, `enabled`, `emailVerified`.
- Attribute values may be strings, numbers or booleans in a request and are stored as strings; an attribute name is 1 to 255 characters. `attributes` present in an update replaces the whole map (a user's attributes are one multi-valued set); absent leaves it alone.
- Unmanaged attributes: no user profile exists yet, so every attribute is unmanaged. The response is the same map as `attributes`.
- Passwords: stored only through `set_password` (PBKDF2). Never in a response, a log line, or an error message. A `temporary` password adds the required action `UPDATE_PASSWORD` to `user_required_action`; a non-temporary one removes it. The token endpoint does not act on required actions yet (a ledger-worthy gap, not part of this slice).
- Password policy (`realm.password_policy`, a string such as `length(8) and digits(1) and notUsername`): `length(n)`, `digits(n)`, `lowerCase(n)`, `upperCase(n)`, `specialChars(n)` and `notUsername` are enforced; other terms are ignored. A password that breaks it gives 400 with the failing rule's name in `errorMessage` and changes nothing.
- Delete removes the user's rows everywhere they live: the foreign-key graph from `purge`, plus sessions (`user_session` and `offline_user_session` where `user_id` is the user, with their client sessions).
- Rust style, handlers and tests follow `AGENTS.md`.

## Review Focus

- Reading, updating, deleting or resetting the password of a user through another realm's path must give 404 and change nothing (cross-realm user access). Test: `a_user_of_another_realm_is_not_reachable`.
- Mixed-case input: creating `Jo` then `jo` must give 409, and listing `username=JO` must find it. Test: `usernames_are_case_insensitive`.
- Two users with no email must both be creatable; two users with the same email conflict unless the realm allows duplicates. Test: `users_without_an_email_never_conflict` and `a_used_email_is_a_conflict_unless_duplicates_are_allowed`.
- A list filter value with SQL wildcards or quotes (`%`, `_`, `'`) must match literally, not as a pattern, and never give 500. Test: `filters_treat_wildcards_as_text`.
- `max` and `first` out of range (negative, huge, not a number) must not 500 or return everything; `max` is capped at 1000. Test: `paging_values_are_bounded`.
- A password is never present in any response or in the user JSON, and a wrong-realm or failed reset leaves the old password working. Test: `a_failed_reset_keeps_the_old_password`.
- Deleting a user removes credentials, attributes, role mappings, group memberships, consents, required actions, federated identities and sessions, and nothing of another user. Test: `deleting_a_user_removes_everything_that_belongs_to_it` (whole-database snapshot, as in slice 2).

---

### Task 1: Lookups, representation, get, unmanaged attributes

**Files:**
- Create: `src/actions/users/mod.rs`, `src/actions/users/lookup.rs`, `src/actions/users/representation.rs`, `src/http/handlers/users.rs`, `src/http/handlers/user_unmanaged_attributes.rs`, `tests/users.rs`
- Modify: `src/actions/mod.rs`, `src/http/handlers/mod.rs`, `src/routes/keycloak.rs`, `src/models/user_attribute.rs` (key `(user_id, name)` note only if the model needs `#[key]` for deletes)

**Interfaces:**
- Consumes: `realm_by_name(name: &str) -> Result<Option<Realm>>`, `admin_error(status: u16, message: &str) -> Response`.
- Produces:
  - `lookup::user_in_realm(realm_id: &str, user_id: &str) -> laravel::Result<Option<UserEntity>>`
  - `representation::user_json(user: &UserEntity, brief: bool) -> laravel::Result<serde_json::Value>`
  - `representation::attributes_of(user_id: &str) -> laravel::Result<serde_json::Map<String, Value>>` (name → array of strings; multi-valued rows share a name)
  - handlers `users::show(Params<(String, String)>)`, `user_unmanaged_attributes::show(Params<(String, String)>)`.

- [ ] **Step 1: Write failing tests** in `tests/users.rs`. Local helpers: `admin_token(&app)` (as `tests/realms.rs`), `realm_row(name)`, `user_row(realm, id, username)` (insert with `create!`, optionally an attribute row `attribute(user_id, name, value)`).
  - `reading_a_user_requires_a_token`: 401 on `GET /admin/realms/master/users/x`.
  - `an_admin_gets_a_user`: user with `first_name`, `email`, `enabled`, `created_timestamp`, attributes `a=1`, `a=2`, `b=x` → 200; `username`, `email`, `firstName`, `enabled`, `emailVerified`, `createdTimestamp` present; `attributes == {"a":["1","2"],"b":["x"]}`; no key `credentials`, `password`, `secretData`.
  - `an_unknown_user_or_realm_is_a_404`: both → 404 with `errorMessage`.
  - `a_user_of_another_realm_is_not_reachable` (the GET half now; Tasks 4, 5, 6 extend it): user in `other`, `GET /admin/realms/acme/users/{id}` → 404.
  - `unmanaged_attributes_lists_every_attribute`: → 200 `{"a":["1","2"],"b":["x"]}`; unknown user 404; requires a token.
- [ ] **Step 2:** Run `DATABASE_URL=postgres://postgres:secret@127.0.0.1/laravel cargo test --test users`. Expected: all FAIL (404 everywhere).
- [ ] **Step 3:** Implement the interfaces and the two handlers; register `GET /users/{user-id}` and `GET /users/{user-id}/unmanagedAttributes` in the `/admin` group of `src/routes/keycloak.rs` (keep the routes grouped by resource; `users/count` and `users/profile` must not be swallowed by `{user-id}`: register the fixed paths first).
- [ ] **Step 4:** Run `cargo test --test users`. Expected: pass.
- [ ] **Step 5:** Commit `src tests` with message "get users and unmanaged attributes".

### Task 2: List and count

**Files:**
- Create: `src/actions/users/search.rs`
- Modify: `src/http/handlers/users.rs`, `src/routes/keycloak.rs`
- Test: `tests/users.rs`

**Interfaces:**
- Consumes: `user_json`, `realm_by_name`.
- Produces: `search::UserFilter` (struct of the 13 filter fields, all `Option`, plus `exact: bool`) built by a `#[laravel::query]` struct in the handler; `search::find(realm_id: &str, filter: &UserFilter, first: u64, max: u64) -> Result<Vec<UserEntity>>` (ordered by username); `search::count(realm_id: &str, filter: &UserFilter) -> Result<u64>`; handlers `users::index(Params<String>, Query<..>)` and `users::count(Params<String>, Query<..>)`.

Filter rules (decided here):
- `username`, `email`, `firstName`, `lastName`: case-insensitive contains; with `exact=true` case-insensitive equality. `%`, `_`, `\` in a value match literally.
- `search`: matches username, email, first name or last name. No `*`: prefix match. Leading and trailing `*`: contains. Wrapped in double quotes: exact. Case-insensitive, literal wildcards as above.
- `enabled`, `emailVerified`: equality.
- `createdAfter`, `createdBefore`: inclusive; a value is epoch milliseconds or `yyyy-MM-dd` (start of that UTC day for After, end of that day for Before); an unparsable value is 400.
- `idpAlias`, `idpUserId`: users with a `federated_identity` row matching all given values.
- `q`: space-separated `key:value` pairs; a user must have an attribute row with that name and that exact value for every pair; a malformed pair is 400.
- `first` default 0, `max` default 100, `max` capped at 1000; negative or non-numeric values fall back to the defaults (framework `#[laravel::query]` behaviour).
- All filters combine with AND. Users of other realms never appear.

- [ ] **Step 1: Write failing tests**:
  - `listing_users_requires_a_token`, `counting_users_requires_a_token`: 401.
  - `an_admin_lists_the_users_of_a_realm`: users in two realms → only that realm's, ordered by username, full representation (has `attributes`).
  - `brief_representation_has_only_the_short_fields`.
  - `paging_values_are_bounded`: 5 users; `first=1&max=2` → users 2 and 3; `max=0`→ empty list or default (assert no 500 and ≤ 1000 items); `first=-1`, `max=abc`, `max=999999` → 200 and never more than 1000.
  - `filters_match_as_documented`: one test per rule above (username contains vs exact, `search` prefix / `*x*` / `"x"`, enabled, emailVerified, createdAfter/Before in both formats, idpAlias+idpUserId, `q` with two pairs), asserting the usernames returned.
  - `an_unparsable_date_or_q_pair_is_a_400`.
  - `filters_treat_wildcards_as_text`: users `a_b`, `axb`, `100%`; `username=a_b&exact=true` → only `a_b`; `username=%25` → only `100%`; value `'` → 200 empty.
  - `usernames_are_case_insensitive` (list half): user `jo`; `username=JO&exact=true` finds it.
  - `count_matches_the_list`: `GET /users/count` with and without filters equals the list length; body is a JSON number.
- [ ] **Step 2:** Run `cargo test --test users`. Expected: new tests FAIL.
- [ ] **Step 3:** Implement with the query builder (`contains_if_some`, `eq_if_some`, `db::any_present`; see `docs/queries.md`); escape LIKE metacharacters before building patterns. Register `GET /users` and `GET /users/count` before `GET /users/{user-id}`.
- [ ] **Step 4:** Run `cargo test`. Expected: pass.
- [ ] **Step 5:** Commit `src tests` with message "list and count users".

### Task 3: Create a user

**Files:**
- Create: `src/actions/users/lifecycle.rs`
- Modify: `src/actions/users/representation.rs`, `src/http/handlers/users.rs`, `src/routes/keycloak.rs`
- Test: `tests/users.rs`

**Interfaces:**
- Consumes: `set_password(user_id: &str, plain: &str) -> Result<()>`.
- Produces:
  - `representation::validate(body: &Value) -> Result<(), String>` (object; types of `username`, `email`, `firstName`, `lastName` strings, `enabled`, `emailVerified` booleans, `attributes` object of scalars or arrays of scalars; lengths and NUL as in the realm rules; username and email rules from Global Constraints; each `credentials` entry an object with string `type` and `value`, optional boolean `temporary`)
  - `lifecycle::create_user(realm: &Realm, body: &Map<String, Value>) -> Result<UserOutcome>` with `pub enum UserOutcome { Saved(String), NameUsed, EmailUsed }` (`Saved` carries the new id)
  - handler `users::store(Params<String>, request: Request)`.

- [ ] **Step 1: Write failing tests**:
  - `creating_a_user_requires_a_token`: 401.
  - `an_admin_creates_a_user`: body with username `Jo`, email `Jo@Example.com`, names, `enabled`, `attributes {"k":["v"]}` → 201, `Location` ends with `/users/{id}`, empty body; the created user reads back with `username == "jo"`, `email == "jo@example.com"`, `createdTimestamp` within the last minute, attributes stored; `enabled` defaults to `true` when absent (Keycloak default is `false`; we follow the spec's silence with `true` is wrong — assert `false` when absent, matching Keycloak).
  - `a_created_user_with_a_password_can_log_in`: body with `credentials: [{"type":"password","value":"secret","temporary":false}]` in realm `acme` that has a signing key and a public client with direct access grants → the token endpoint returns 200; the stored password is not in any later response.
  - `a_temporary_password_adds_a_required_action`: `temporary: true` → a `user_required_action` row `UPDATE_PASSWORD`.
  - `usernames_are_case_insensitive` (create half): `Jo` then `jo` → 409.
  - `a_used_name_is_a_conflict`: 409, one user.
  - `users_without_an_email_never_conflict`: two creates without email → both 201.
  - `a_used_email_is_a_conflict_unless_duplicates_are_allowed`: same email twice → 409; after the realm sets `duplicate_emails_allowed = true` → 201.
  - `invalid_bodies_are_rejected`: `[]`, `{}` (no username), blank username, `{"username":5}`, `{"username":"a","enabled":"yes"}`, email `a@`, name over 255, NUL in a value, bad `credentials` entry → each 400 with `errorMessage`, nothing created.
  - `an_unknown_realm_is_a_404`.
  - `a_password_that_breaks_the_policy_creates_nothing`: realm `password_policy = "length(8)"`, short password → 400 and no user row (the whole create is one transaction). (The policy code lands in Task 6; until then mark this test `#[ignore = "needs Task 6"]` and remove the attribute in Task 6.)
- [ ] **Step 2:** Run `cargo test --test users`. Expected: new tests FAIL.
- [ ] **Step 3:** Implement. One transaction: user row (id UUID, `created_timestamp` now in ms, `email_constraint` rule), attributes, credentials, required action. Map `db::is_unique_violation` to `NameUsed` or `EmailUsed` by the violated constraint name carried in the error text only after the helper says it is a unique violation (pre-check username and email first so the common path never relies on it).
- [ ] **Step 4:** Run `cargo test`. Expected: pass.
- [ ] **Step 5:** Commit `src tests` with message "create users".

### Task 4: Update a user

**Files:**
- Modify: `src/actions/users/lifecycle.rs`, `src/http/handlers/users.rs`, `src/routes/keycloak.rs`
- Test: `tests/users.rs`

**Interfaces:**
- Consumes: `validate`, `user_in_realm`, `UserOutcome`.
- Produces: `lifecycle::update_user(realm: &Realm, user: &UserEntity, body: &Map<String, Value>) -> Result<UserOutcome>` (`Saved` carries the user id); handler `users::update(Params<(String, String)>, request: Request)`.

- [ ] **Step 1: Write failing tests**:
  - `updating_a_user_requires_a_token`.
  - `an_admin_updates_a_user`: PUT of `firstName`, `email`, `enabled: false`, `emailVerified` → 204; GET shows them; absent fields unchanged; `createdTimestamp` in the body is ignored.
  - `attributes_present_replace_the_whole_map`: PUT `{"attributes":{"b":["y"]}}` removes `a`; a PUT without `attributes` leaves them.
  - `a_rename_changes_the_username_and_keeps_the_id`: lowercase rule applies.
  - `a_rename_to_a_used_name_or_email_is_a_conflict`: 409, both users unchanged.
  - `a_user_keeping_its_own_name_and_email_is_not_a_conflict`: PUT with the user's current values → 204.
  - `invalid_update_bodies_are_rejected`: same table as create (minus the required username): 400, nothing changed.
  - `a_user_of_another_realm_is_not_reachable` (PUT half): 404, unchanged.
  - `an_unknown_user_is_a_404`.
- [ ] **Step 2:** Run `cargo test --test users`. Expected: new tests FAIL.
- [ ] **Step 3:** Implement in one transaction; recompute `email_constraint` when the email or the realm's duplicate setting changes the rule.
- [ ] **Step 4:** Run `cargo test`. Expected: pass.
- [ ] **Step 5:** Commit `src tests` with message "update users".

### Task 5: Delete a user

**Files:**
- Modify: `src/actions/users/lifecycle.rs`, `src/actions/realms/lifecycle.rs` (extract and `pub` a `purge_sessions_where(column: &str, value: &str)` that `purge_sessions(realm_id)` calls with `"realm_id"`), `src/http/handlers/users.rs`, `src/routes/keycloak.rs`
- Test: `tests/users.rs`

**Interfaces:**
- Produces: `lifecycle::delete_user(user_id: &str) -> Result<()>`; handler `users::destroy(Params<(String, String)>)`.

- [ ] **Step 1: Write failing tests**:
  - `deleting_a_user_requires_a_token`.
  - `deleting_a_user_removes_everything_that_belongs_to_it`: populate a user with credential, attributes, a role mapping, group membership, consent, required action, federated identity, a user session with a client session, an offline session with its client session, plus a second user with the same kinds of rows; snapshot every table (as `tests/realms.rs::snapshot`); delete user one; snapshot equals the snapshot taken before user one was created (second user included in both). Response 204, `GET` then 404.
  - `a_user_of_another_realm_is_not_reachable` (DELETE half): 404, user still exists.
  - `an_unknown_user_is_a_404`.
- [ ] **Step 2:** Run `cargo test --test users`. Expected: new tests FAIL.
- [ ] **Step 3:** Implement: `purge("user_entity", "id", id)` plus the session purge by `user_id`, in one transaction.
- [ ] **Step 4:** Run `cargo test`. Expected: pass (slice 2's realm tests still green).
- [ ] **Step 5:** Commit `src tests` with message "delete users".

### Task 6: Password policy and reset-password

**Files:**
- Create: `src/actions/auth/password_policy.rs`, `src/http/handlers/user_password.rs`
- Modify: `src/actions/auth/mod.rs`, `src/actions/users/lifecycle.rs` (create applies the policy), `src/http/handlers/mod.rs`, `src/routes/keycloak.rs`, `tests/users.rs` (remove the `#[ignore]` from Task 3)

**Interfaces:**
- Produces: `password_policy::check(policy: Option<&str>, username: &str, password: &str) -> Result<(), String>` (`Err` carries the failing rule, e.g. `Invalid password: minimum length 8.`); `lifecycle::reset_password(user: &UserEntity, password: &str, temporary: bool) -> Result<()>`; handler `user_password::update(Params<(String, String)>, request: Request)`.

- [ ] **Step 1: Write failing tests**: unit-style cases through HTTP in `tests/users.rs`, plus `tests/password_policy.rs` for `check` (plain function, no app): `length(8)`, `digits(2)`, `lowerCase(1)`, `upperCase(1)`, `specialChars(1)`, `notUsername`, `length(8) and digits(1)` together, an unknown term ignored, `None` and empty accept anything.
  - `resetting_a_password_requires_a_token`.
  - `an_admin_resets_a_password`: body `{"type":"password","value":"new-secret","temporary":false}` → 204; the token endpoint accepts `new-secret` and rejects the old one.
  - `a_temporary_reset_adds_the_required_action_and_a_permanent_one_removes_it`.
  - `a_password_that_breaks_the_policy_is_a_400`: realm policy `length(8)` → 400 with `errorMessage` mentioning length; old password still works. Test: `a_failed_reset_keeps_the_old_password`.
  - `invalid_reset_bodies_are_rejected`: `{}`, `{"type":"otp","value":"x"}`, missing or empty `value`, value over 1000 characters (ledger-visible cap), NUL → 400, old password still works.
  - `the_reset_response_never_contains_the_password`: 204 with an empty body; the user JSON has no password field.
  - `a_user_of_another_realm_is_not_reachable` (reset half): 404, old password still works.
- [ ] **Step 2:** Run `cargo test --test users --test password_policy`. Expected: new tests FAIL (the `#[ignore]`d create test runs too, after removing the attribute).
- [ ] **Step 3:** Implement. `reset_password` runs `set_password` and the required-action change in one transaction. Cap `value` at 1000 characters so one request cannot ask PBKDF2 to hash megabytes.
- [ ] **Step 4:** Run `cargo test`. Expected: pass.
- [ ] **Step 5:** Commit `src tests` with message "reset user passwords and enforce the password policy".

### Task 7: Whole-slice checks

- [ ] **Step 1:** `cargo fmt`, then `cargo clippy --all-targets`. Expected: no warnings. If `cargo fmt` touches files outside this slice's diff, `git checkout` those files before committing.
- [ ] **Step 2:** `DATABASE_URL=postgres://postgres:secret@127.0.0.1/laravel cargo test`. Expected: all pass.
- [ ] **Step 3:** Amend `openspec/specs/users/spec.md` for rulings made here (username lowercase, 400 for unstorable values, 404 for a user of another realm, `q` and date 400s) and `openspec/specs/user-credentials/spec.md` (reset-password: 400 names the failing rule). Run `npx openspec validate --specs --no-interactive`. Expected: 58 passed.
- [ ] **Step 4:** Run the coverage script (417 operations, each in exactly one spec). Expected: 417 present, 0 missing, 0 duplicate, extras only `GET /admin/whoami` and the token endpoint.
- [ ] **Step 5:** `cargo run -- route:list`. Expected: the 8 user routes under the `/admin` group with the `AdminTokens` guard.
- [ ] **Step 6:** Commit any formatting or spec change with message "format and specs".
