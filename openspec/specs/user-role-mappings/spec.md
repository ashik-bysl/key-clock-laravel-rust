# user-role-mappings Specification

## Purpose
Map realm roles to users. Backed by `src/models/user_entity.rs` and `src/models/keycloak_role.rs`. Client-level role mappings are in a separate tag.

## Requirements

### Requirement: List role mappings of a user
`GET /admin/realms/{realm}/users/{user-id}/role-mappings`

The system SHALL return realm-level and client-level role mappings of a user.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with both levels

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view roles
- **THEN** the response is 403

### Requirement: Add realm roles to a user
`POST /admin/realms/{realm}/users/{user-id}/role-mappings/realm`

The system SHALL map the listed realm roles to a user.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the roles are mapped

#### Scenario: Invalid request
- **WHEN** the role list is invalid
- **THEN** the response is 400

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage roles
- **THEN** the response is 403

#### Scenario: Unknown target
- **WHEN** the role or owner does not exist
- **THEN** the response is 404

#### Scenario: Server failure
- **WHEN** the mapping cannot be stored
- **THEN** the response is 500

### Requirement: Remove realm roles from a user
`DELETE /admin/realms/{realm}/users/{user-id}/role-mappings/realm`

The system SHALL remove the listed realm roles from a user.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the roles are no longer mapped

#### Scenario: Invalid request
- **WHEN** the role list is invalid
- **THEN** the response is 400

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage roles
- **THEN** the response is 403

#### Scenario: Unknown target
- **WHEN** the role or owner does not exist
- **THEN** the response is 404

#### Scenario: Server failure
- **WHEN** the mapping cannot be stored
- **THEN** the response is 500

### Requirement: List realm roles of a user
`GET /admin/realms/{realm}/users/{user-id}/role-mappings/realm`

The system SHALL return the realm roles mapped directly to a user.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the roles

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view roles
- **THEN** the response is 403

### Requirement: List assignable realm roles for a user
`GET /admin/realms/{realm}/users/{user-id}/role-mappings/realm/available`

The system SHALL return the realm roles that can still be mapped to a user.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 and excludes roles already mapped

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view roles
- **THEN** the response is 403

### Requirement: List effective realm roles of a user
`GET /admin/realms/{realm}/users/{user-id}/role-mappings/realm/composite`

The system SHALL return the realm roles effective for a user, resolving composite roles recursively.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 including roles reached through composites

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view roles
- **THEN** the response is 403
