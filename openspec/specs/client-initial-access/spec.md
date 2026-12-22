# client-initial-access Specification

## Purpose
Create and revoke initial access tokens used for dynamic client registration. Backed by `src/models/client_initial_access.rs`. The token value SHALL be shown once, at creation.

## Requirements

### Requirement: List initial access tokens
`GET /admin/realms/{realm}/clients-initial-access`

The system SHALL return the realm's initial access tokens without token values.

#### Scenario: Success
- **WHEN** a caller lists
- **THEN** the response is 200 with id, expiration, count, and remaining count per token

### Requirement: Create an initial access token
`POST /admin/realms/{realm}/clients-initial-access`

The system SHALL create a token limited by `expiration` (seconds) and `count` (uses), and return the token value.

#### Scenario: Success
- **WHEN** a caller posts expiration and count
- **THEN** the response is 201 with the token value

### Requirement: Delete an initial access token
`DELETE /admin/realms/{realm}/clients-initial-access/{id}`

The system SHALL delete the token so it can no longer register clients.

#### Scenario: Success
- **WHEN** a caller deletes an existing token
- **THEN** the response is 204
