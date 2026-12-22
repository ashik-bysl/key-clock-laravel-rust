# authz-scopes Specification

## Purpose
Manage authorization scopes of a client's resource server. Backed by `src/models/resource_server_scope.rs`.

## Requirements

### Requirement: List authorization scopes
`GET /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/scope`

The system SHALL return scopes filtered by `name` or `scopeId`, paged by `first` and `max`.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the scopes

#### Scenario: Paging
- **WHEN** a caller passes `first=0&max=5`
- **THEN** the response is 200 with at most 5 entries

### Requirement: Create an authorization scope
`POST /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/scope`

The system SHALL create a scope from the representation.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the created scope

### Requirement: Search scopes by name
`GET /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/scope/search`

The system SHALL return the scope whose name matches `name`.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the scope

#### Scenario: No content
- **WHEN** no scope has the name
- **THEN** the response is 204

#### Scenario: Bad request
- **WHEN** `name` is missing
- **THEN** the response is 400

### Requirement: Get an authorization scope
`GET /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/scope/{scope-id}`

The system SHALL return the scope with the given id.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the scope

#### Scenario: Unknown target
- **WHEN** the scope does not exist
- **THEN** the response is 404

### Requirement: Update an authorization scope
`PUT /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/scope/{scope-id}`

The system SHALL update the scope from the representation.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 and the changes are stored

### Requirement: Delete an authorization scope
`DELETE /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/scope/{scope-id}`

The system SHALL delete the scope and detach it from resources and permissions.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 and the scope is gone

### Requirement: List permissions of a scope
`GET /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/scope/{scope-id}/permissions`

The system SHALL return the permissions that use the scope.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the permissions

#### Scenario: Unknown target
- **WHEN** the scope does not exist
- **THEN** the response is 404

### Requirement: List resources of a scope
`GET /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/scope/{scope-id}/resources`

The system SHALL return the resources that have the scope.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the resources

#### Scenario: Unknown target
- **WHEN** the scope does not exist
- **THEN** the response is 404
