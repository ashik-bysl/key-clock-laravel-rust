# scope-mappings-of-clients Specification

## Purpose
Control which roles a client's tokens may carry when full scope is off. Backed by `src/models/client.rs` and `src/models/keycloak_role.rs`.

## Requirements

### Requirement: List all scope mappings of a client
`GET /admin/realms/{realm}/clients/{client-uuid}/scope-mappings`

The system SHALL return realm-level and client-level scope mappings of a client.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with both levels

#### Scenario: Unknown client
- **WHEN** the realm has no client with the id
- **THEN** the response is 404

### Requirement: List client roles in scope of a client
`GET /admin/realms/{realm}/clients/{client-uuid}/scope-mappings/clients/{client}`

The system SHALL return the client's roles mapped to the scope of a client.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the roles

#### Scenario: Unknown client of the roles
- **WHEN** the realm has no client with the `{client}` id
- **THEN** the response is 404

#### Scenario: Unknown client
- **WHEN** the realm has no client with the id
- **THEN** the response is 404

### Requirement: Add client roles to scope of a client
`POST /admin/realms/{realm}/clients/{client-uuid}/scope-mappings/clients/{client}`

The system SHALL add the listed client roles to the scope of a client.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the roles are in scope; adding a role already in scope changes nothing

#### Scenario: Invalid request
- **WHEN** the body is not a list of at most 1000 roles with a string id and name
- **THEN** the response is 400

#### Scenario: Unknown role
- **WHEN** a listed role does not exist at that level with that id and name
- **THEN** the response is 404 and nothing is added

#### Scenario: Unknown client of the roles
- **WHEN** the realm has no client with the `{client}` id
- **THEN** the response is 404

#### Scenario: Unknown client
- **WHEN** the realm has no client with the id
- **THEN** the response is 404

### Requirement: Remove client roles from scope of a client
`DELETE /admin/realms/{realm}/clients/{client-uuid}/scope-mappings/clients/{client}`

The system SHALL remove the listed client roles from the scope of a client.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the roles are out of scope

#### Scenario: No body
- **WHEN** the request carries no body
- **THEN** the response is 204 and every mapping of that level is removed

#### Scenario: Invalid request
- **WHEN** the body is not a list of at most 1000 roles with a string id and name, or is multipart
- **THEN** the response is 400 and nothing is removed

#### Scenario: Unknown role
- **WHEN** a listed role does not exist at that level with that id and name
- **THEN** the response is 404 and nothing is removed

#### Scenario: Unknown client of the roles
- **WHEN** the realm has no client with the `{client}` id
- **THEN** the response is 404

#### Scenario: Unknown client
- **WHEN** the realm has no client with the id
- **THEN** the response is 404

### Requirement: List assignable client roles for scope of a client
`GET /admin/realms/{realm}/clients/{client-uuid}/scope-mappings/clients/{client}/available`

The system SHALL return the client's roles that can still be added to the scope of a client.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 and excludes roles already in scope, including those reached through composites

#### Scenario: Unknown client of the roles
- **WHEN** the realm has no client with the `{client}` id
- **THEN** the response is 404

#### Scenario: Unknown client
- **WHEN** the realm has no client with the id
- **THEN** the response is 404

### Requirement: List effective client roles in scope of a client
`GET /admin/realms/{realm}/clients/{client-uuid}/scope-mappings/clients/{client}/composite`

The system SHALL return the client's roles effective in the scope of a client, resolving composites. With `briefRepresentation=false` it SHALL include attributes.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 including roles reached through composites and the client's own roles, with every role of the level when the client has full scope, and no roles inherited from groups

#### Scenario: Unknown client of the roles
- **WHEN** the realm has no client with the `{client}` id
- **THEN** the response is 404

#### Scenario: Unknown client
- **WHEN** the realm has no client with the id
- **THEN** the response is 404

### Requirement: List realm roles in scope of a client
`GET /admin/realms/{realm}/clients/{client-uuid}/scope-mappings/realm`

The system SHALL return the realm roles mapped to the scope of a client.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the roles

#### Scenario: Unknown client
- **WHEN** the realm has no client with the id
- **THEN** the response is 404

### Requirement: Add realm roles to scope of a client
`POST /admin/realms/{realm}/clients/{client-uuid}/scope-mappings/realm`

The system SHALL add the listed realm roles to the scope of a client.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the roles are in scope; adding a role already in scope changes nothing

#### Scenario: Invalid request
- **WHEN** the body is not a list of at most 1000 roles with a string id and name
- **THEN** the response is 400

#### Scenario: Unknown role
- **WHEN** a listed role does not exist at that level with that id and name
- **THEN** the response is 404 and nothing is added

#### Scenario: Unknown client
- **WHEN** the realm has no client with the id
- **THEN** the response is 404

### Requirement: Remove realm roles from scope of a client
`DELETE /admin/realms/{realm}/clients/{client-uuid}/scope-mappings/realm`

The system SHALL remove the listed realm roles from the scope of a client.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the roles are out of scope

#### Scenario: No body
- **WHEN** the request carries no body
- **THEN** the response is 204 and every mapping of that level is removed

#### Scenario: Invalid request
- **WHEN** the body is not a list of at most 1000 roles with a string id and name, or is multipart
- **THEN** the response is 400 and nothing is removed

#### Scenario: Unknown role
- **WHEN** a listed role does not exist at that level with that id and name
- **THEN** the response is 404 and nothing is removed

#### Scenario: Unknown client
- **WHEN** the realm has no client with the id
- **THEN** the response is 404

### Requirement: List assignable realm roles for scope of a client
`GET /admin/realms/{realm}/clients/{client-uuid}/scope-mappings/realm/available`

The system SHALL return the realm roles that can still be added to the scope of a client.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 and excludes roles already in scope, including those reached through composites

#### Scenario: Unknown client
- **WHEN** the realm has no client with the id
- **THEN** the response is 404

### Requirement: List effective realm roles in scope of a client
`GET /admin/realms/{realm}/clients/{client-uuid}/scope-mappings/realm/composite`

The system SHALL return the realm roles effective in the scope of a client, resolving composites recursively.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 including roles reached through composites and the client's own roles, with every role of the level when the client has full scope, and no roles inherited from groups

#### Scenario: Unknown client
- **WHEN** the realm has no client with the id
- **THEN** the response is 404
