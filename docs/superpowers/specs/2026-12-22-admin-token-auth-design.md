# Admin token auth (slice 1 of the handlers)

## Intent
The 56 OpenSpec specs say callers get 401/403 without permission, but the app has no bearer-token login. Slice 1 adds Keycloak-shaped token auth so every later admin handler is built and tested against real auth.

## Goals
- `POST /realms/{realm}/protocol/openid-connect/token`, password grant, returns a signed RS256 JWT access token.
- Guard on `/admin/**`: no or bad token gives 401; valid token without an admin role gives 403.
- A console command seeds the `master` realm, its signing key, the `admin-cli` client, an `admin` user, and the `admin` realm role.
- Spec first: `openspec/specs/token-endpoint/spec.md` and `openspec/specs/admin-api-auth/spec.md`, then tests, then code.

## Non-goals
- Refresh tokens, other grants (client credentials, code), JWKS and discovery endpoints, token introspection, logout endpoint.
- Fine-grained per-realm roles (`realm-management` client roles). Slice 1 treats the realm role `admin` in `master` as full admin.
- Brute-force lockout (spec exists in `attack-detection`; later).
- Any other handler. Realms is slice 2.

## Anti-goals
- A shortcut that would not match Keycloak's token shape (HS256 secret, opaque tokens).
- Password hashes or private keys in any response or log.

## Constraints
- Laravel for Rust 0.4: stateless auth uses `RequestGuard` with `Authenticate::via::<Guard>()` and `request.bearer_token()` (docs `authentication.md`, "Stateless authentication"). Read the exact trait bounds before coding.
- The framework `Authenticatable` derive expects a `password` field; `user_entity` has none. Passwords live in `credential` rows (`secret_data`, `credential_data` JSON, PBKDF2). The guard must use a custom principal or wrapper. Settle in the plan after reading the trait.
- Tables already exist: `realm`, `user_entity`, `credential`, `client`, `keycloak_role`, `user_role_mapping`, `component`, `component_config`.
- New crates needed: JWT signing (`jsonwebtoken`), RSA key generation (`rsa`), PBKDF2 with SHA-512 (`pbkdf2`, `sha2`). Add only these.
- Rust style and tests follow `AGENTS.md`: HTTP feature tests with `#[laravel::test]`, handlers lean, one sub-resource module per concern.

## Approaches
1. **Signed RS256 JWT, Keycloak shape (chosen).** Stateless, matches Keycloak clients, reuses `realm-keys` data. Costs two or three crates and key handling.
2. Opaque DB token. Simple, but not Keycloak-compatible and needs a new table.
3. HS256 JWT from an env secret. Quick, but wrong shape for JWKS and `realm-keys` later.

## Design
- **Signing key:** an RSA 2048 key per realm, stored as Keycloak does: a `component` row (provider `rsa-generated`, type `org.keycloak.keys.KeyProvider`) with `component_config` rows for `privateKey`, `certificate`, `priority`. The seed command creates it. The token endpoint reads the highest-priority active key.
- **Token request:** form body `grant_type=password`, `client_id`, `username`, `password`. Realm comes from the path. Unknown realm, client, or user gives the same OAuth error as a wrong password (`invalid_grant`, 401) so callers cannot probe.
- **Password check:** load the user's `credential` of type `password`, parse `credential_data` (algorithm, iterations) and `secret_data` (hash, salt), verify PBKDF2-HMAC-SHA512 in constant time. Disabled user or realm fails the same way.
- **Access token claims:** `iss` (`{base}/realms/{realm}`), `sub` (user id), `azp` (client id), `exp` (realm access token lifespan, default 60 s from `realm.access_token_lifespan`), `iat`, `jti`, `preferred_username`, `realm_access.roles`. Header carries `kid` and `alg=RS256`.
- **Response:** 200 JSON with `access_token`, `token_type=Bearer`, `expires_in`. No refresh token in slice 1.
- **Guard:** reads `Authorization: Bearer`; verifies signature against the `master` realm key (admin tokens must come from `master`), `exp`, and `iss`; loads the principal; requires realm role `admin`. 401 with `WWW-Authenticate: Bearer` for missing, malformed, expired, or badly signed tokens. 403 for a valid token without the role.
- **Seed command:** `laravel keycloak:seed-admin` (name is my call) creates the pieces above, takes the admin password from an env var or prompt, and is safe to run twice (no duplicates).
- **Where things go:** guard in `src/http/guards.rs`; token handler in `src/http/handlers/token.rs`; JWT and password helpers as small functions in `src/actions/auth/`; seed command in `src/console/`; routes in `src/routes/` (`/realms/...` public, `/admin/**` under the guard).

## Left to the builder
- Exact guard type and principal shape once the trait is read.
- Whether role lookup uses the `keycloak_role` and `user_role_mapping` tables directly or a model helper.
- Key rotation and `kid` format (use the component id).
- Test fixtures: a factory or seed helper that makes realm, key, client, user, role, and a known password hash.
