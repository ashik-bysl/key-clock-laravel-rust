# user-client-role-mappings Specification

## Purpose
Map client roles to users. Backed by `src/models/user_entity.rs`, `src/models/client.rs`, and `src/models/keycloak_role.rs`. Realm-level mappings are in `user-role-mappings`.

## Requirements

### Requirement: List client roles mapped to a user
`GET /admin/realms/{realm}/users/{user-id}/role-mappings/clients/{client-id}`

The system SHALL return the roles of the client that are mapped directly to a user.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the roles

### Requirement: Add client roles to a user
`POST /admin/realms/{realm}/users/{user-id}/role-mappings/clients/{client-id}`

The system SHALL map the listed roles of the client to a user.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the roles are mapped

### Requirement: Remove client roles from a user
`DELETE /admin/realms/{realm}/users/{user-id}/role-mappings/clients/{client-id}`

The system SHALL remove the listed roles of the client from a user.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the roles are no longer mapped

### Requirement: List assignable client roles for a user
`GET /admin/realms/{realm}/users/{user-id}/role-mappings/clients/{client-id}/available`

The system SHALL return the client's roles that can still be mapped to a user.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 and excludes roles already mapped

### Requirement: List effective client roles of a user
`GET /admin/realms/{realm}/users/{user-id}/role-mappings/clients/{client-id}/composite`

The system SHALL return the client's roles effective for a user, resolving composite roles recursively. With `briefRepresentation=false` it SHALL include attributes.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 including roles reached through composites
