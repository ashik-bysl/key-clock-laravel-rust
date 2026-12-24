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

#### Scenario: Filters and order
- **WHEN** a caller passes `name` or `scopeId`
- **THEN** `name` is a case-insensitive substring, `scopeId` an exact id, results are ordered by name then id, `max` defaults to 100 and is at most 1000, and a bad or negative `first` or `max` falls back to its default; a NUL in a filter is 400

#### Scenario: Shape
- **WHEN** a caller lists
- **THEN** each scope is `{id, name, iconUri, displayName}`, empty fields left out

#### Scenario: No resource server or client
- **WHEN** the client has no resource server, or does not exist in the realm
- **THEN** the response is 404 `Resource server not found.` or `Client not found.`

### Requirement: Create an authorization scope
`POST /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/scope`

The system SHALL create a scope from the representation.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 201 with the created scope as the body

#### Scenario: Name used
- **WHEN** another scope of the same resource server has the name; the same name in another resource server is allowed
- **THEN** the response is 409 `Authorization scope already exists.`

#### Scenario: Invalid body
- **WHEN** the body is not an object, the name is missing, empty, over 255 characters or has NUL, or `iconUri` or `displayName` is not text of at most 255 characters without NUL
- **THEN** the response is 400 and nothing is stored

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

#### Scenario: Exact match
- **WHEN** a caller searches
- **THEN** the name must match exactly, including letter case; a missing, empty or NUL-bearing `name` is 400

### Requirement: Get an authorization scope
`GET /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/scope/{scope-id}`

The system SHALL return the scope with the given id.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the scope

#### Scenario: Unknown target
- **WHEN** the scope does not exist
- **THEN** the response is 404

#### Scenario: Message
- **WHEN** the scope is not in the client's resource server
- **THEN** the response is 404 `Authorization scope not found.`

### Requirement: Update an authorization scope
`PUT /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/scope/{scope-id}`

The system SHALL update the scope from the representation.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the changes are stored

#### Scenario: Whole replace
- **WHEN** a caller puts a scope
- **THEN** the name, icon and display name are replaced, a field left out is cleared, and a body `id` is ignored

#### Scenario: Name used
- **WHEN** another scope of the same resource server has the new name
- **THEN** the response is 409 `Authorization scope already exists.` and nothing changes

#### Scenario: Unknown scope or invalid body
- **WHEN** the scope is not in the resource server, or the body is invalid
- **THEN** the response is 404 `Authorization scope not found.` or 400

### Requirement: Delete an authorization scope
`DELETE /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/scope/{scope-id}`

The system SHALL delete the scope and detach it from resources and permissions.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the scope is gone

#### Scenario: Links only
- **WHEN** a scope is deleted
- **THEN** its links to resources and permissions, and any permission ticket naming it, are removed; the resources, the policies and the links of other scopes stay

#### Scenario: Unknown scope
- **WHEN** the scope is not in the resource server
- **THEN** the response is 404 `Authorization scope not found.`

### Requirement: List permissions of a scope
`GET /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/scope/{scope-id}/permissions`

The system SHALL return the permissions that use the scope.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the permissions

#### Scenario: Unknown target
- **WHEN** the scope does not exist
- **THEN** the response is 404

#### Scenario: Shape
- **WHEN** a caller lists
- **THEN** only policies of type `resource` or `scope` linked to the scope are returned, ordered by name then id, each `{id, name, description, type, logic, decisionStrategy}` with `logic` `POSITIVE` or `NEGATIVE`

### Requirement: List resources of a scope
`GET /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/scope/{scope-id}/resources`

The system SHALL return the resources that have the scope.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the resources

#### Scenario: Unknown target
- **WHEN** the scope does not exist
- **THEN** the response is 404

#### Scenario: Shape
- **WHEN** a caller lists
- **THEN** resources are ordered by name then id, each `{_id, name, type, icon_uri, displayName, ownerManagedAccess, owner: {id}, uris}`, empty fields and an empty `uris` left out

