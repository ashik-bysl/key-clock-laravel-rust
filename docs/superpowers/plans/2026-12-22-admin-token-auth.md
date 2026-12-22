# Admin Token Auth Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Keycloak-shaped admin login: a password-grant token endpoint that signs RS256 JWTs, and a guard that protects `/admin/**` with them.

**Architecture:** Small action functions in `src/actions/auth/` (password, keys, roles, token, seed) hold the logic. One handler (`token.rs`) serves the token endpoint. One `RequestGuard` (`AdminTokens`) checks bearer tokens on `/admin/**`. Specs are written first, then tests, then code.

**Tech Stack:** Laravel for Rust 0.4 (Postgres), `jsonwebtoken`, `rsa`, `pbkdf2`, `sha2`.

**Spec:** `docs/superpowers/specs/2026-12-22-admin-token-auth-design.md`

## Global Constraints

- Realm role `admin` in realm `master` means full admin. No other roles in slice 1.
- Token request: form body `grant_type=password`, `client_id`, `username`, `password`; path `/realms/{realm}/protocol/openid-connect/token`.
- Unknown realm, client, user, or wrong password: the same response, 401 `{"error":"invalid_grant","error_description":"Invalid user credentials"}`.
- Disabled user, disabled realm, or disabled client: same 401 `invalid_grant`.
- Only public clients with `direct_access_grants_enabled`. A client with a secret gets 401 `invalid_client`.
- Missing field: 400 `invalid_request`. Other `grant_type`: 400 `unsupported_grant_type`.
- Success: 200 JSON `access_token`, `token_type` = `Bearer`, `expires_in`. No refresh token.
- Access token: header `alg` = `RS256` and `kid`; claims `iss` = `{APP_URL}/realms/{realm}`, `sub`, `azp`, `exp`, `iat`, `jti`, `preferred_username`, `realm_access.roles`. Lifetime = `realm.access_token_lifespan` seconds, 60 when null.
- Password: PBKDF2-HMAC-SHA512, 64-byte output, 210000 iterations for new hashes. Stored in `credential` (`type` = `password`): `credential_data` = `{"hashIterations":N,"algorithm":"pbkdf2-sha512","additionalParameters":{}}`, `secret_data` = `{"value":"<base64 hash>","salt":"<base64 salt>","additionalParameters":{}}`. Verify in constant time.
- Signing key: RSA 2048, stored as a `component` (`provider_id` = `rsa-generated`, `provider_type` = `org.keycloak.keys.KeyProvider`) with `component_config` rows `privateKey` (PKCS#8 PEM), `publicKey` (SPKI PEM), `priority` (`100`), `active` (`true`), `enabled` (`true`). `kid` = component id.
- Guard: only tokens whose `iss` is `{APP_URL}/realms/master` and signed by master's active key. No token or not a bearer token: 401 with `WWW-Authenticate: Bearer`. Bad, expired, or wrongly signed token: same 401. Valid token without role `admin`: 403.
- Secrets (private key, password hash, token) never appear in logs or responses other than the access token itself.
- Rust style and tests follow `AGENTS.md`. Before the first test, read the `testing-laravel-rust-apps` skill and `docs/testing.md` of the installed framework (`node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs`) for database and fixture setup.

## Review Focus

- A token past `exp` must give 401 on `/admin/whoami`. Test: `an_expired_token_is_rejected`.
- A token signed by a different RSA key must give 401. Test: `a_token_from_another_key_is_rejected`.
- A token with `alg` = `HS256` signed with the public key bytes, or `alg` = `none`, must give 401. Test: `algorithm_confusion_is_rejected`.
- A valid token issued by another realm (`iss` differs) must give 401 on `/admin/**`. Test: `a_token_from_another_realm_is_rejected`.
- A user who exists but has no `admin` role gets a token, and `/admin/whoami` gives 403, not 401. Test: `a_user_without_the_admin_role_is_forbidden`.
- Running the seed twice creates one realm, one user, one key. Test: `seeding_twice_creates_no_duplicates`.

## Interfaces (defined across tasks)

All under `src/actions/auth/` unless noted. `type Result<T> = laravel::Result<T>`.

- `password.rs`: `pub fn hash_password(plain: &str, salt: &[u8], iterations: u32) -> Vec<u8>`; `pub async fn set_password(user_id: &str, plain: &str) -> Result<()>`; `pub async fn check_password(user_id: &str, plain: &str) -> Result<bool>`.
- `keys.rs`: `pub struct SigningKey { pub kid: String, pub private_pem: String, pub public_pem: String }`; `pub async fn create_signing_key(realm_id: &str) -> Result<SigningKey>`; `pub async fn active_signing_key(realm_id: &str) -> Result<Option<SigningKey>>`.
- `roles.rs`: `pub async fn realm_role_names(user_id: &str) -> Result<Vec<String>>`. Uses new model `src/models/user_role_mapping.rs` (`UserRoleMapping { role_id: String, user_id: String }`, table `user_role_mapping`).
- `token.rs`: `pub struct AccessClaims { pub iss: String, pub sub: String, pub azp: String, pub exp: i64, pub iat: i64, pub jti: String, pub preferred_username: String, pub realm_access: RealmAccess }`; `pub struct RealmAccess { pub roles: Vec<String> }`; `pub fn issuer(realm_name: &str) -> String`; `pub fn issue(key: &SigningKey, claims: &AccessClaims) -> Result<String>`; `pub fn verify(key: &SigningKey, issuer: &str, token: &str) -> Option<AccessClaims>` (None for any failure).
- `seed.rs`: `pub struct SeededAdmin { pub realm_id: String, pub user_id: String, pub client_id: String }`; `pub async fn seed_admin(password: &str) -> Result<SeededAdmin>`. Realm name `master`, client id `admin-cli`, username `admin`.
- `src/http/handlers/token.rs`: `pub async fn store(...)` for the token endpoint.
- `src/http/guards.rs`: `pub struct AdminTokens` with `RequestGuard`; `pub struct AdminPrincipal { pub user_id: String, pub username: String, pub roles: Vec<String> }`.

## Plan notes (calls beyond the design doc)

- The design doc listed a `certificate` config on the key; slice 1 stores `publicKey` instead because certificates need an X.509 crate and no JWKS exists yet.
- Tests need a protected route. Slice 1 adds `GET /admin/whoami` (not in `openapi.yaml`) returning `{"sub","preferred_username","roles"}`. It is documented in the `admin-api-auth` spec as an extension.

---

### Task 1: Write the specs

**Files:**
- Create: `openspec/specs/token-endpoint/spec.md`, `openspec/specs/admin-api-auth/spec.md`

**Interfaces:**
- Produces: the contract Tasks 5 and 6 test against.

- [ ] **Step 1:** Write `token-endpoint/spec.md` in the existing format (`# token-endpoint Specification`, `## Purpose`, `### Requirement:` with the operation in backticks, WHEN/THEN scenarios). One requirement, `POST /realms/{realm}/protocol/openid-connect/token`. Scenarios: success (200 with the three fields and an RS256 token with the listed claims), wrong password, unknown user, unknown realm, unknown client, disabled user (all 401 `invalid_grant`, same body), confidential client (401 `invalid_client`), missing field (400 `invalid_request`), other grant type (400 `unsupported_grant_type`).
- [ ] **Step 2:** Write `admin-api-auth/spec.md`: requirement "Authenticate admin requests" for `/admin/**` (scenarios: no header 401 with `WWW-Authenticate: Bearer`, expired token 401, wrong signature 401, other-realm token 401, valid token without role 403, valid admin token passes) and requirement "Who am I" for `GET /admin/whoami` (extension; 200 with sub, preferred_username, roles).
- [ ] **Step 3:** Run `npx openspec validate --specs --no-interactive`. Expected: all specs pass (58).
- [ ] **Step 4:** Commit `openspec/specs/token-endpoint openspec/specs/admin-api-auth` with message "spec: token endpoint and admin api auth".

### Task 2: Dependencies and password hashing

**Files:**
- Modify: `Cargo.toml`, `src/lib.rs` (declare `actions`)
- Create: `src/actions/mod.rs`, `src/actions/auth/mod.rs`, `src/actions/auth/password.rs`, `tests/password.rs`

**Interfaces:**
- Produces: `hash_password`, `set_password`, `check_password` (see Interfaces).

- [ ] **Step 1:** Run `cargo add jsonwebtoken rsa pbkdf2 sha2 base64 rand`. Check `Cargo.toml` lists them. Enable crate features each needs (`rsa` with `pem`, `pbkdf2` with `simple` not needed; use `pbkdf2::pbkdf2_hmac::<Sha512>`).
- [ ] **Step 2:** Write failing tests in `tests/password.rs`: `hash_password_matches_a_known_vector` (compute the expected base64 once with `python3 -c "import hashlib,base64;print(base64.b64encode(hashlib.pbkdf2_hmac('sha512',b'secret',b'saltsalt',1000,64)).decode())"` and assert `hash_password("secret", b"saltsalt", 1000)` encodes to it); `check_password_accepts_the_right_password` and `check_password_rejects_a_wrong_password` (create a user with `set_password`, then check); `check_password_is_false_for_a_user_without_credentials`.
- [ ] **Step 3:** Run `cargo test --test password`. Expected: FAIL, functions not defined.
- [ ] **Step 4:** Implement the three functions per Global Constraints. `set_password` generates a 16-byte random salt and writes one `credential` row (replace an existing password credential for the user). `check_password` parses the JSON, uses the stored iteration count, and compares with a constant-time equality.
- [ ] **Step 5:** Run `cargo test --test password`. Expected: 4 passed.
- [ ] **Step 6:** Commit `Cargo.toml Cargo.lock src/lib.rs src/actions tests/password.rs` with message "add password hashing".

### Task 3: Signing keys, roles, and tokens

**Files:**
- Create: `src/actions/auth/keys.rs`, `src/actions/auth/roles.rs`, `src/actions/auth/token.rs`, `src/models/user_role_mapping.rs`, `tests/tokens.rs`
- Modify: `src/actions/auth/mod.rs`, `src/models/mod.rs`

**Interfaces:**
- Consumes: nothing from Task 2.
- Produces: `SigningKey`, `create_signing_key`, `active_signing_key`, `realm_role_names`, `AccessClaims`, `RealmAccess`, `issuer`, `issue`, `verify`.

- [ ] **Step 1:** Add the `UserRoleMapping` model for table `user_role_mapping` following the style of sibling models (`src/models/keycloak_role.rs`); check the column names in migration `2026_12_21_000082_create_user_role_mapping_table.rs`. Register it in `src/models/mod.rs`.
- [ ] **Step 2:** Write failing tests in `tests/tokens.rs`: `a_created_key_is_found_as_the_active_key` (realm row, `create_signing_key`, `active_signing_key` returns the same `kid`); `an_issued_token_verifies` (issue then verify returns the claims); `a_token_from_another_key_is_rejected` (verify with a second key returns None); `an_expired_token_is_rejected` (`exp` in the past); `a_token_for_another_issuer_is_rejected`; `algorithm_confusion_is_rejected` (hand-build an HS256 token and an `alg: none` token; verify returns None for both); `realm_role_names_lists_mapped_realm_roles`.
- [ ] **Step 3:** Run `cargo test --test tokens`. Expected: FAIL, items not defined.
- [ ] **Step 4:** Implement. `create_signing_key`: generate RSA 2048, write the `component` and `component_config` rows from Global Constraints, return the key. `active_signing_key`: highest `priority` component of provider `rsa-generated` for the realm with `active` and `enabled` true. `issue`: RS256 with `kid` header. `verify`: pin `Algorithm::RS256` only, require `exp`, check `iss`, return None on any error. `issuer`: `{APP_URL}/realms/{name}`; read `APP_URL` through the framework configuration (see `docs/configuration.md`).
- [ ] **Step 5:** Run `cargo test --test tokens`. Expected: 7 passed.
- [ ] **Step 6:** Commit the new files with message "add signing keys, realm roles, and access tokens".

### Task 4: Seed admin

**Files:**
- Create: `src/actions/auth/seed.rs`, `tests/seed.rs`
- Modify: `src/actions/auth/mod.rs`

**Interfaces:**
- Consumes: `set_password`, `create_signing_key`, `active_signing_key` (Tasks 2, 3).
- Produces: `SeededAdmin`, `seed_admin`. Later tests use `seed_admin("password")` as their fixture.

- [ ] **Step 1:** Write failing tests in `tests/seed.rs`: `seeding_creates_the_master_realm_admin_user_and_client` (realm `master`, user `admin` enabled with a password credential, client `admin-cli` public with direct access grants, role `admin` mapped to the user, one active signing key); `seeding_twice_creates_no_duplicates` (call twice, same ids, counts of realm, user, client, role mapping, key component all 1).
- [ ] **Step 2:** Run `cargo test --test seed`. Expected: FAIL.
- [ ] **Step 3:** Implement `seed_admin` so each piece is created only if missing (look up by realm name, username, client id, role name). A second call keeps the existing password.
- [ ] **Step 4:** Run `cargo test --test seed`. Expected: 2 passed.
- [ ] **Step 5:** Commit with message "add admin seeding".

### Task 5: Token endpoint

**Files:**
- Create: `src/http/handlers/token.rs`, `tests/token_endpoint.rs`
- Modify: `src/http/handlers/mod.rs`, `src/routes/web.rs` or `src/routes/api.rs` (choose the stateless `api` group if it can serve the exact path without an `/api` prefix; otherwise register under a new route group with no session and no CSRF check; read `docs/routing.md`)

**Interfaces:**
- Consumes: `seed_admin`, `check_password`, `active_signing_key`, `realm_role_names`, `issue`, `issuer`.
- Produces: the endpoint `POST /realms/{realm}/protocol/openid-connect/token`.

- [ ] **Step 1:** Write failing tests in `tests/token_endpoint.rs`, one per scenario in `openspec/specs/token-endpoint/spec.md`: `the_admin_can_get_a_token` (200, `token_type` Bearer, token verifies with the master key and carries role `admin`); `a_wrong_password_is_rejected`, `an_unknown_user_is_rejected`, `an_unknown_realm_is_rejected`, `an_unknown_client_is_rejected` (all 401 and the identical JSON body as the wrong-password case); `a_disabled_user_is_rejected`; `a_confidential_client_is_rejected` (401 `invalid_client`); `a_missing_field_is_a_bad_request` (400 `invalid_request`); `another_grant_type_is_unsupported` (400 `unsupported_grant_type`).
- [ ] **Step 2:** Run `cargo test --test token_endpoint`. Expected: FAIL, 404 from the router.
- [ ] **Step 3:** Implement `token::store` with a form input struct (`#[laravel::input]`, read `docs/requests.md`). Follow Global Constraints for each branch; build errors as JSON with the OAuth error fields, not as validation redirects.
- [ ] **Step 4:** Run `cargo test --test token_endpoint`. Expected: 9 passed.
- [ ] **Step 5:** Commit with message "add token endpoint".

### Task 6: Admin guard

**Files:**
- Create: `src/http/guards.rs`, `tests/admin_auth.rs`
- Modify: `src/http/mod.rs`, `src/routes/api.rs` (add the `/admin` group with `Authenticate::via::<AdminTokens>()` and `GET /admin/whoami`), `src/http/handlers/mod.rs`; add `src/http/handlers/whoami.rs`

**Interfaces:**
- Consumes: `active_signing_key`, `verify`, `issuer`, `realm_role_names`, `seed_admin`.
- Produces: `AdminTokens`, `AdminPrincipal`, route `GET /admin/whoami`.

- [ ] **Step 1:** Read `docs/authentication.md` "Stateless authentication" and check the bounds on `RequestGuard::User` and on `Authenticated<T>`. If `Authenticatable` is required, implement it by hand for `AdminPrincipal` with no password. Record the finding in the commit message.
- [ ] **Step 2:** Write failing tests in `tests/admin_auth.rs`, helper `admin_token(app)` that seeds and posts to the token endpoint: `a_request_without_a_token_is_unauthorized` (401 and `WWW-Authenticate: Bearer`); `an_admin_token_is_accepted` (200 from `/admin/whoami` with `preferred_username` admin and role `admin`); `an_expired_token_is_rejected`; `a_token_from_another_key_is_rejected`; `a_token_from_another_realm_is_rejected` (create a second realm and key, issue a token for it); `a_user_without_the_admin_role_is_forbidden` (create a user, no role mapping, issue a token; 403).
- [ ] **Step 3:** Run `cargo test --test admin_auth`. Expected: FAIL.
- [ ] **Step 4:** Implement `AdminTokens`: no bearer header returns `Err(abort(401).with_header("WWW-Authenticate","Bearer"))`; any verify failure returns the same error; valid token without `admin` returns `Err(abort(403))`; otherwise `Ok(Some(AdminPrincipal))`. Resolve the master realm and key per request. Add the route group and `whoami` handler.
- [ ] **Step 5:** Run `cargo test --test admin_auth`. Expected: 6 passed.
- [ ] **Step 6:** Commit with message "add admin token guard".

### Task 7: Seed command

**Files:**
- Create: `src/console/seed_admin.rs`
- Modify: `src/console/mod.rs`

**Interfaces:**
- Consumes: `seed_admin`.
- Produces: console command `keycloak:seed-admin`.

- [ ] **Step 1:** Implement the command per `docs/console.md` "Writing commands": reads the password from env `KEYCLOAK_ADMIN_PASSWORD`, otherwise prompts without echo; fails with a clear message when empty; prints realm, user, and client ids but never the password.
- [ ] **Step 2:** Run `cargo run -- list`. Expected: output lists `keycloak:seed-admin`.
- [ ] **Step 3:** Run `KEYCLOAK_ADMIN_PASSWORD=test-pass cargo run -- keycloak:seed-admin` against the dev database, twice. Expected: exit 0 both times, second run reports the same ids. If no dev database is available, say so in the ledger and skip this step.
- [ ] **Step 4:** Commit with message "add keycloak:seed-admin command".

### Task 8: Whole-slice checks

- [ ] **Step 1:** Run `cargo fmt` and `cargo clippy --all-targets`. Expected: no warnings.
- [ ] **Step 2:** Run `cargo test`. Expected: all tests pass, including the existing `api` test.
- [ ] **Step 3:** Run `npx openspec validate --specs --no-interactive`. Expected: 58 passed. Run the coverage script; the only extras are `POST /realms/{realm}/protocol/openid-connect/token` and `GET /admin/whoami`, which are not in `openapi.yaml`.
- [ ] **Step 4:** Commit any formatting changes with message "format".
