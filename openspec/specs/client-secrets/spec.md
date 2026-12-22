# client-secrets Specification

## Purpose
Read and rotate client secrets and the registration access token. Backed by `src/models/client.rs`. Secrets SHALL NOT be written to logs.

## Requirements

### Requirement: Get the client secret
`GET /admin/realms/{realm}/clients/{client-uuid}/client-secret`

The system SHALL return the current secret of a confidential client.

#### Scenario: Success
- **WHEN** a caller gets the secret
- **THEN** the response is 200 with the secret value

### Requirement: Generate a new client secret
`POST /admin/realms/{realm}/clients/{client-uuid}/client-secret`

The system SHALL generate a new secret for the client and return it. The old secret stops working unless secret rotation keeps it as the rotated secret.

#### Scenario: Success
- **WHEN** a caller posts to regenerate
- **THEN** the response is 200 with the new secret and the old value is no longer current

### Requirement: Get the rotated client secret
`GET /admin/realms/{realm}/clients/{client-uuid}/client-secret/rotated`

The system SHALL return the rotated (previous) secret while it is still valid.

#### Scenario: Success
- **WHEN** a rotated secret exists
- **THEN** the response is 200 with it

### Requirement: Invalidate the rotated client secret
`DELETE /admin/realms/{realm}/clients/{client-uuid}/client-secret/rotated`

The system SHALL invalidate the rotated secret.

#### Scenario: Success
- **WHEN** a rotated secret exists
- **THEN** the response is 200 and the rotated secret no longer authenticates

### Requirement: Generate a registration access token
`POST /admin/realms/{realm}/clients/{client-uuid}/registration-access-token`

The system SHALL generate a new registration access token for the client and return it once.

#### Scenario: Success
- **WHEN** a caller posts
- **THEN** the response is 200 with the new token and the previous token stops working
