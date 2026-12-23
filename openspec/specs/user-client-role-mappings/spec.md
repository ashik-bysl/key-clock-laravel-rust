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

Each entry SHALL carry the `id` and `name` of a role at that level. If any role is missing, belongs to another realm or level, or has a different name, the system SHALL reject the whole request and change nothing. Mapping a role twice SHALL change nothing.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the roles are mapped

#### Scenario: Invalid request
- **WHEN** the body is not an array of at most 1000 entries that each have a string `id` and a string `name`
- **THEN** the response is 400

#### Scenario: Unknown target
- **WHEN** the owner, the client, or any listed role does not exist at that level, or its name does not match its id
- **THEN** the response is 404 and nothing is changed

### Requirement: Remove client roles from a user
`DELETE /admin/realms/{realm}/users/{user-id}/role-mappings/clients/{client-id}`

The system SHALL remove the listed roles of the client from a user.

Roles that are not mapped SHALL be ignored, and one unknown role SHALL reject the whole request. A request with no body SHALL remove every direct mapping of that level; an empty list SHALL remove none.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the roles are no longer mapped

#### Scenario: Invalid request
- **WHEN** the body is not an array of at most 1000 entries that each have a string `id` and a string `name`
- **THEN** the response is 400

#### Scenario: Unknown target
- **WHEN** the owner, the client, or any listed role does not exist at that level, or its name does not match its id
- **THEN** the response is 404 and nothing is changed

#### Scenario: No body
- **WHEN** the request has no body
- **THEN** the response is 204 and every direct mapping of that level is removed

### Requirement: List assignable client roles for a user
`GET /admin/realms/{realm}/users/{user-id}/role-mappings/clients/{client-id}/available`

The system SHALL return the client's roles that can still be mapped to a user.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 and excludes roles the owner already has, whether mapped directly, through a composite, or through a group

### Requirement: List effective client roles of a user
`GET /admin/realms/{realm}/users/{user-id}/role-mappings/clients/{client-id}/composite`

The system SHALL return the client's roles effective for a user, resolving composite roles recursively and including roles of the user's groups and their ancestor groups. With `briefRepresentation=false` it SHALL include attributes.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 including roles reached through composites and groups
