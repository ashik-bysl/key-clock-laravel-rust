# scope-mappings-of-client-scopes Specification

## Purpose
Control which roles a client scope's tokens may carry. Backed by `src/models/client_scope.rs` and `src/models/keycloak_role.rs`. The `/client-templates` paths are a legacy alias with identical behaviour.

## Requirements

### Requirement: List all scope mappings of a client scope
`GET /admin/realms/{realm}/client-scopes/{client-scope-id}/scope-mappings`

The system SHALL return realm-level and client-level scope mappings of a client scope.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with both levels

### Requirement: List client roles in scope of a client scope
`GET /admin/realms/{realm}/client-scopes/{client-scope-id}/scope-mappings/clients/{client}`

The system SHALL return the client's roles mapped to the scope of a client scope.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the roles

### Requirement: Add client roles to scope of a client scope
`POST /admin/realms/{realm}/client-scopes/{client-scope-id}/scope-mappings/clients/{client}`

The system SHALL add the listed client roles to the scope of a client scope.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the roles are in scope

### Requirement: Remove client roles from scope of a client scope
`DELETE /admin/realms/{realm}/client-scopes/{client-scope-id}/scope-mappings/clients/{client}`

The system SHALL remove the listed client roles from the scope of a client scope.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the roles are out of scope

### Requirement: List assignable client roles for scope of a client scope
`GET /admin/realms/{realm}/client-scopes/{client-scope-id}/scope-mappings/clients/{client}/available`

The system SHALL return the client's roles that can still be added to the scope of a client scope.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 and excludes roles already in scope

### Requirement: List effective client roles in scope of a client scope
`GET /admin/realms/{realm}/client-scopes/{client-scope-id}/scope-mappings/clients/{client}/composite`

The system SHALL return the client's roles effective in the scope of a client scope, resolving composites. With `briefRepresentation=false` it SHALL include attributes.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 including roles reached through composites

### Requirement: List realm roles in scope of a client scope
`GET /admin/realms/{realm}/client-scopes/{client-scope-id}/scope-mappings/realm`

The system SHALL return the realm roles mapped to the scope of a client scope.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the roles

### Requirement: Add realm roles to scope of a client scope
`POST /admin/realms/{realm}/client-scopes/{client-scope-id}/scope-mappings/realm`

The system SHALL add the listed realm roles to the scope of a client scope.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the roles are in scope

### Requirement: Remove realm roles from scope of a client scope
`DELETE /admin/realms/{realm}/client-scopes/{client-scope-id}/scope-mappings/realm`

The system SHALL remove the listed realm roles from the scope of a client scope.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the roles are out of scope

### Requirement: List assignable realm roles for scope of a client scope
`GET /admin/realms/{realm}/client-scopes/{client-scope-id}/scope-mappings/realm/available`

The system SHALL return the realm roles that can still be added to the scope of a client scope.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 and excludes roles already in scope

### Requirement: List effective realm roles in scope of a client scope
`GET /admin/realms/{realm}/client-scopes/{client-scope-id}/scope-mappings/realm/composite`

The system SHALL return the realm roles effective in the scope of a client scope, resolving composites recursively.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 including roles reached through composites

### Requirement: List all scope mappings of a client scope (legacy alias)
`GET /admin/realms/{realm}/client-templates/{client-scope-id}/scope-mappings`

The system SHALL return realm-level and client-level scope mappings of a client scope.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with both levels

### Requirement: List client roles in scope of a client scope (legacy alias)
`GET /admin/realms/{realm}/client-templates/{client-scope-id}/scope-mappings/clients/{client}`

The system SHALL return the client's roles mapped to the scope of a client scope.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the roles

### Requirement: Add client roles to scope of a client scope (legacy alias)
`POST /admin/realms/{realm}/client-templates/{client-scope-id}/scope-mappings/clients/{client}`

The system SHALL add the listed client roles to the scope of a client scope.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the roles are in scope

### Requirement: Remove client roles from scope of a client scope (legacy alias)
`DELETE /admin/realms/{realm}/client-templates/{client-scope-id}/scope-mappings/clients/{client}`

The system SHALL remove the listed client roles from the scope of a client scope.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the roles are out of scope

### Requirement: List assignable client roles for scope of a client scope (legacy alias)
`GET /admin/realms/{realm}/client-templates/{client-scope-id}/scope-mappings/clients/{client}/available`

The system SHALL return the client's roles that can still be added to the scope of a client scope.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 and excludes roles already in scope

### Requirement: List effective client roles in scope of a client scope (legacy alias)
`GET /admin/realms/{realm}/client-templates/{client-scope-id}/scope-mappings/clients/{client}/composite`

The system SHALL return the client's roles effective in the scope of a client scope, resolving composites. With `briefRepresentation=false` it SHALL include attributes.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 including roles reached through composites

### Requirement: List realm roles in scope of a client scope (legacy alias)
`GET /admin/realms/{realm}/client-templates/{client-scope-id}/scope-mappings/realm`

The system SHALL return the realm roles mapped to the scope of a client scope.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the roles

### Requirement: Add realm roles to scope of a client scope (legacy alias)
`POST /admin/realms/{realm}/client-templates/{client-scope-id}/scope-mappings/realm`

The system SHALL add the listed realm roles to the scope of a client scope.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the roles are in scope

### Requirement: Remove realm roles from scope of a client scope (legacy alias)
`DELETE /admin/realms/{realm}/client-templates/{client-scope-id}/scope-mappings/realm`

The system SHALL remove the listed realm roles from the scope of a client scope.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the roles are out of scope

### Requirement: List assignable realm roles for scope of a client scope (legacy alias)
`GET /admin/realms/{realm}/client-templates/{client-scope-id}/scope-mappings/realm/available`

The system SHALL return the realm roles that can still be added to the scope of a client scope.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 and excludes roles already in scope

### Requirement: List effective realm roles in scope of a client scope (legacy alias)
`GET /admin/realms/{realm}/client-templates/{client-scope-id}/scope-mappings/realm/composite`

The system SHALL return the realm roles effective in the scope of a client scope, resolving composites recursively.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 including roles reached through composites
