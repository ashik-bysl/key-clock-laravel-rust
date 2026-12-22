# token-endpoint Specification

## Purpose
Issue signed access tokens for the password grant. Not part of `openapi.yaml`, which describes only the Admin REST API. Backed by `src/models/user_entity.rs`, `src/models/credential.rs`, `src/models/client.rs`, and signing keys in `src/models/component.rs` and `src/models/component_config.rs`. Passwords, password hashes, and private keys SHALL NOT appear in responses or logs.

## Requirements

### Requirement: Issue an access token with the password grant
`POST /realms/{realm}/protocol/openid-connect/token`

The system SHALL accept a form body with `grant_type=password`, `client_id`, `username`, and `password`. It SHALL answer with a JSON body holding `access_token`, `token_type` (`Bearer`), and `expires_in`. It SHALL NOT return a refresh token. The access token SHALL be a JWT signed with RS256 by the realm's active key, with the key id in the `kid` header, and claims `iss` (`{APP_URL}/realms/{realm}`), `sub`, `azp`, `exp`, `iat`, `jti`, `preferred_username`, and `realm_access.roles`. Its lifetime SHALL be the realm's access token lifespan in seconds, or 60 when the realm sets none. Only public clients with direct access grants enabled MAY use this grant.

#### Scenario: Success
- **WHEN** an enabled user posts the right password for an enabled public client with direct access grants
- **THEN** the response is 200 with `access_token`, `token_type` `Bearer`, and `expires_in`, and the token verifies with the realm's public key and lists the user's realm roles

#### Scenario: Wrong password
- **WHEN** the password does not match
- **THEN** the response is 401 with `error` `invalid_grant` and `error_description` `Invalid user credentials`

#### Scenario: Unknown user
- **WHEN** the username does not exist in the realm
- **THEN** the response is 401 with the same body as a wrong password

#### Scenario: Unknown realm
- **WHEN** the realm does not exist
- **THEN** the response is 401 with the same body as a wrong password

#### Scenario: Unknown client
- **WHEN** the client id does not exist in the realm
- **THEN** the response is 401 with the same body as a wrong password

#### Scenario: Disabled user, client, or realm
- **WHEN** the user, the client, or the realm is disabled
- **THEN** the response is 401 with the same body as a wrong password

#### Scenario: Confidential client or no direct access grants
- **WHEN** the client has a secret, is not public, or has direct access grants disabled
- **THEN** the response is 401 with `error` `invalid_client`

#### Scenario: Missing field
- **WHEN** `grant_type`, `client_id`, `username`, or `password` is missing
- **THEN** the response is 400 with `error` `invalid_request`

#### Scenario: Other grant type
- **WHEN** `grant_type` is not `password`
- **THEN** the response is 400 with `error` `unsupported_grant_type`

#### Scenario: Too many attempts
- **WHEN** a client sends more than 10 token requests in a minute
- **THEN** the response is 429 and the request is not processed
