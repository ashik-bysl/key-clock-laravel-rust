# org-group-client-role-mappings Specification

## Purpose
Map client roles to groups of an organization. Backed by `src/models/keycloak_group.rs`, `src/models/client.rs`, and `src/models/keycloak_role.rs`. Realm-level mappings are in `org-group-role-mappings`.

## Requirements

### Requirement: List client roles mapped to an organization group
`GET /admin/realms/{realm}/organizations/{org-id}/groups/{group-id}/role-mappings/clients/{client-id}`

The system SHALL return the roles of the client that are mapped directly to an organization group.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the roles

### Requirement: Add client roles to an organization group
`POST /admin/realms/{realm}/organizations/{org-id}/groups/{group-id}/role-mappings/clients/{client-id}`

The system SHALL map the listed roles of the client to an organization group.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the roles are mapped

### Requirement: Remove client roles from an organization group
`DELETE /admin/realms/{realm}/organizations/{org-id}/groups/{group-id}/role-mappings/clients/{client-id}`

The system SHALL remove the listed roles of the client from an organization group.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the roles are no longer mapped

### Requirement: List assignable client roles for an organization group
`GET /admin/realms/{realm}/organizations/{org-id}/groups/{group-id}/role-mappings/clients/{client-id}/available`

The system SHALL return the client's roles that can still be mapped to an organization group.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 and excludes roles already mapped

### Requirement: List effective client roles of an organization group
`GET /admin/realms/{realm}/organizations/{org-id}/groups/{group-id}/role-mappings/clients/{client-id}/composite`

The system SHALL return the client's roles effective for an organization group, resolving composite roles recursively. With `briefRepresentation=false` it SHALL include attributes.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 including roles reached through composites
