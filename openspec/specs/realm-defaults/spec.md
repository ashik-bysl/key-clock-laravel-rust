# realm-defaults Specification

## Purpose
Manage the realm's default groups and default or optional client scopes, and look up a group by path. Backed by table `realm_default_groups` (`src/models/realm.rs`), `src/models/keycloak_group.rs`, `src/models/client_scope.rs`.

## Requirements

### Requirement: List default groups
`GET /admin/realms/{realm}/default-groups`

The system SHALL return the groups new users join by default (id and name only).

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the groups

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage the realm
- **THEN** the response is 403

### Requirement: Add a default group
`PUT /admin/realms/{realm}/default-groups/{groupId}`

The system SHALL make the group a default group.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the group is a default

#### Scenario: Unknown group
- **WHEN** the group does not exist
- **THEN** the response is 404

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage the realm
- **THEN** the response is 403

### Requirement: Remove a default group
`DELETE /admin/realms/{realm}/default-groups/{groupId}`

The system SHALL remove the group from the default groups.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204

#### Scenario: Unknown group
- **WHEN** the group does not exist
- **THEN** the response is 404

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage the realm
- **THEN** the response is 403

### Requirement: List realm default client scopes
`GET /admin/realms/{realm}/default-default-client-scopes`

The system SHALL return the realm's default client scopes (id and name only).

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the scopes

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage the realm
- **THEN** the response is 403

### Requirement: Add a realm default client scope
`PUT /admin/realms/{realm}/default-default-client-scopes/{clientScopeId}`

The system SHALL add the client scope to the realm's default client scopes.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204

#### Scenario: Unknown client scope
- **WHEN** the client scope does not exist
- **THEN** the response is 404

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage the realm
- **THEN** the response is 403

### Requirement: Remove a realm default client scope
`DELETE /admin/realms/{realm}/default-default-client-scopes/{clientScopeId}`

The system SHALL remove the client scope from the realm's default client scopes.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204

#### Scenario: Unknown client scope
- **WHEN** the client scope does not exist
- **THEN** the response is 404

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage the realm
- **THEN** the response is 403

### Requirement: List realm optional client scopes
`GET /admin/realms/{realm}/default-optional-client-scopes`

The system SHALL return the realm's optional client scopes (id and name only).

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the scopes

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage the realm
- **THEN** the response is 403

### Requirement: Add a realm optional client scope
`PUT /admin/realms/{realm}/default-optional-client-scopes/{clientScopeId}`

The system SHALL add the client scope to the realm's optional client scopes.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204

#### Scenario: Unknown client scope
- **WHEN** the client scope does not exist
- **THEN** the response is 404

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage the realm
- **THEN** the response is 403

### Requirement: Remove a realm optional client scope
`DELETE /admin/realms/{realm}/default-optional-client-scopes/{clientScopeId}`

The system SHALL remove the client scope from the realm's optional client scopes.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204

#### Scenario: Unknown client scope
- **WHEN** the client scope does not exist
- **THEN** the response is 404

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage the realm
- **THEN** the response is 403

### Requirement: Get a group by path
`GET /admin/realms/{realm}/group-by-path/{path}`

The system SHALL return the group at the given path. The path MAY contain slashes (for example `/parent/child`).

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the group

#### Scenario: Unknown group
- **WHEN** the group does not exist
- **THEN** the response is 404

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view groups
- **THEN** the response is 403
