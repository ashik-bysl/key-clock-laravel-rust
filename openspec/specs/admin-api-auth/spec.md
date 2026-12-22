# admin-api-auth Specification

## Purpose
Protect every `/admin/**` route with a bearer access token from the `master` realm, and expose a small whoami route for checks. Backed by `src/models/user_entity.rs`, `src/models/keycloak_role.rs`, and signing keys in `src/models/component.rs`. In slice 1, a user is an admin when they hold the realm role `admin` in `master`. The whoami route is an extension and is not part of `openapi.yaml`.

## Requirements

### Requirement: Authenticate admin requests
`/admin/**`

The system SHALL require an `Authorization: Bearer` access token on every `/admin/**` request. The token SHALL be signed with RS256 by the active key of the `master` realm, SHALL be unexpired, and SHALL have `iss` equal to `{APP_URL}/realms/master`. Other algorithms, including `none` and `HS256`, SHALL be rejected. The token's user SHALL hold the realm role `admin`.

#### Scenario: No token
- **WHEN** a request has no `Authorization` header, or it is not a bearer token
- **THEN** the response is 401 with the header `WWW-Authenticate: Bearer`

#### Scenario: Expired token
- **WHEN** the token's `exp` is in the past
- **THEN** the response is 401 with the header `WWW-Authenticate: Bearer`

#### Scenario: Wrong signature
- **WHEN** the token is signed by a key other than master's active key
- **THEN** the response is 401 with the header `WWW-Authenticate: Bearer`

#### Scenario: Wrong algorithm
- **WHEN** the token uses `alg` `none` or `HS256`
- **THEN** the response is 401 with the header `WWW-Authenticate: Bearer`

#### Scenario: Token from another realm
- **WHEN** the token's `iss` names a realm other than `master`
- **THEN** the response is 401 with the header `WWW-Authenticate: Bearer`

#### Scenario: Disabled or deleted admin
- **WHEN** the token's user is disabled or no longer exists in `master`
- **THEN** the response is 401 with the header `WWW-Authenticate: Bearer`

#### Scenario: Disabled master realm
- **WHEN** the `master` realm is disabled
- **THEN** the response is 401 with the header `WWW-Authenticate: Bearer`

#### Scenario: Valid token without the admin role
- **WHEN** the token is valid but its user lacks the realm role `admin`
- **THEN** the response is 403

#### Scenario: Valid admin token
- **WHEN** the token is valid and its user holds the realm role `admin`
- **THEN** the request reaches its handler

### Requirement: Show the calling admin
`GET /admin/whoami`

The system SHALL return the calling admin's user id as `sub`, `preferred_username`, and the realm role names as `roles`. This route is an extension used to check authentication.

#### Scenario: Success
- **WHEN** an admin calls it with a valid token
- **THEN** the response is 200 with `sub`, `preferred_username`, and `roles`
