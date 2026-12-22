# user-sessions-and-links Specification

## Purpose
Manage a user's sessions, consents, group membership, and federated identity links, and impersonate or log out the user. Backed by `src/models/user_session.rs`, `src/models/user_consent.rs`, `src/models/keycloak_group.rs`. Federated identity requirements use table `federated_identity` (migration `2026_12_21_000072`); no model exists for it yet.

## Requirements

### Requirement: List user consents
`GET /admin/realms/{realm}/users/{user-id}/consents`

The system SHALL return the consents the user granted.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the consents

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view the user
- **THEN** the response is 403

### Requirement: Revoke a user consent
`DELETE /admin/realms/{realm}/users/{user-id}/consents/{client}`

The system SHALL revoke the consent and offline tokens for the client.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204

#### Scenario: Unknown consent
- **WHEN** the consent does not exist
- **THEN** the response is 404

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage users in the realm
- **THEN** the response is 403

### Requirement: List federated identities
`GET /admin/realms/{realm}/users/{user-id}/federated-identity`

The system SHALL return the social logins linked to the user.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the identities

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view the user
- **THEN** the response is 403

### Requirement: List identity provider links
`GET /admin/realms/{realm}/users/{user-id}/federated-identity-links`

The system SHALL return identity provider links, filtered by `search` and `linked`, paged by `first` and `max`.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the links

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view the user
- **THEN** the response is 403

### Requirement: Link a federated identity
`POST /admin/realms/{realm}/users/{user-id}/federated-identity/{provider}`

The system SHALL link the user to the provider identity in the body.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204

#### Scenario: Already linked
- **WHEN** the user already has a link to the provider
- **THEN** the response is 409

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage users in the realm
- **THEN** the response is 403

### Requirement: Unlink a federated identity
`DELETE /admin/realms/{realm}/users/{user-id}/federated-identity/{provider}`

The system SHALL remove the user's link to the provider.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204

#### Scenario: Unknown link
- **WHEN** the link does not exist
- **THEN** the response is 404

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage users in the realm
- **THEN** the response is 403

### Requirement: List user groups
`GET /admin/realms/{realm}/users/{user-id}/groups`

The system SHALL return the groups the user belongs to, filtered by `search`, paged by `first` and `max`. With `briefRepresentation=true` it SHALL return a reduced form.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the groups

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view the user
- **THEN** the response is 403

### Requirement: Count user groups
`GET /admin/realms/{realm}/users/{user-id}/groups/count`

The system SHALL return the number of groups the user belongs to, filtered by `search`.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the count

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view the user
- **THEN** the response is 403

### Requirement: Add a user to a group
`PUT /admin/realms/{realm}/users/{user-id}/groups/{groupId}`

The system SHALL add the user to the group.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204

#### Scenario: Unknown group
- **WHEN** the group does not exist
- **THEN** the response is 404

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage users in the realm
- **THEN** the response is 403

### Requirement: Remove a user from a group
`DELETE /admin/realms/{realm}/users/{user-id}/groups/{groupId}`

The system SHALL remove the user from the group.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204

#### Scenario: Bad request
- **WHEN** the membership cannot be removed
- **THEN** the response is 400

#### Scenario: Unknown group
- **WHEN** the group does not exist
- **THEN** the response is 404

#### Scenario: Server failure
- **WHEN** the removal fails
- **THEN** the response is 500

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage users in the realm
- **THEN** the response is 403

### Requirement: Impersonate a user
`POST /admin/realms/{realm}/users/{user-id}/impersonation`

The system SHALL create a session for the user and return a redirect to it. Only a caller with the impersonation permission MAY do this.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the redirect

#### Scenario: Bad request
- **WHEN** the user cannot be impersonated
- **THEN** the response is 400

#### Scenario: Caller lacks permission
- **WHEN** the caller lacks the impersonation permission
- **THEN** the response is 403

### Requirement: Log out a user
`POST /admin/realms/{realm}/users/{user-id}/logout`

The system SHALL remove all sessions of the user and notify clients.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the user has no sessions

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage users in the realm
- **THEN** the response is 403

### Requirement: List offline sessions for a client
`GET /admin/realms/{realm}/users/{user-id}/offline-sessions/{clientUuid}`

The system SHALL return the user's offline sessions for the client.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the sessions

#### Scenario: Unknown client
- **WHEN** the client does not exist
- **THEN** the response is 404

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view the user
- **THEN** the response is 403

### Requirement: List user sessions
`GET /admin/realms/{realm}/users/{user-id}/sessions`

The system SHALL return the user's active sessions.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the sessions

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view the user
- **THEN** the response is 403
