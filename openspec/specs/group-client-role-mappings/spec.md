# group-client-role-mappings Specification

## Purpose
Map client roles to groups. Backed by `src/models/keycloak_group.rs`, `src/models/client.rs`, and `src/models/keycloak_role.rs`. Realm-level mappings are in `group-role-mappings`.

## Requirements

### Requirement: List client roles mapped to a group
`GET /admin/realms/{realm}/groups/{group-id}/role-mappings/clients/{client-id}`

The system SHALL return the roles of the client that are mapped directly to a group.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the roles

### Requirement: Add client roles to a group
`POST /admin/realms/{realm}/groups/{group-id}/role-mappings/clients/{client-id}`

The system SHALL map the listed roles of the client to a group.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the roles are mapped

### Requirement: Remove client roles from a group
`DELETE /admin/realms/{realm}/groups/{group-id}/role-mappings/clients/{client-id}`

The system SHALL remove the listed roles of the client from a group.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the roles are no longer mapped

### Requirement: List assignable client roles for a group
`GET /admin/realms/{realm}/groups/{group-id}/role-mappings/clients/{client-id}/available`

The system SHALL return the client's roles that can still be mapped to a group.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 and excludes roles already mapped

### Requirement: List effective client roles of a group
`GET /admin/realms/{realm}/groups/{group-id}/role-mappings/clients/{client-id}/composite`

The system SHALL return the client's roles effective for a group, resolving composite roles recursively. With `briefRepresentation=false` it SHALL include attributes.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 including roles reached through composites
