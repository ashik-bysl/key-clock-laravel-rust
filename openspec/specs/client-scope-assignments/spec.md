# client-scope-assignments Specification

## Purpose
Assign default and optional client scopes to a client. Backed by `src/models/client.rs` and `src/models/client_scope.rs`.

## Requirements

### Requirement: List available client scopes
`GET /admin/realms/{realm}/clients/{client-uuid}/available-client-scopes`

The system SHALL return summaries of realm scopes that can still be assigned to the client.

#### Scenario: Success
- **WHEN** a caller lists
- **THEN** the response is 200 and excludes scopes already assigned

### Requirement: List default client scopes of a client
`GET /admin/realms/{realm}/clients/{client-uuid}/default-client-scopes`

The system SHALL return the client's default scopes with name, id, and description.

#### Scenario: Success
- **WHEN** a caller lists
- **THEN** the response is 200 with the scopes

### Requirement: Assign a default client scope
`PUT /admin/realms/{realm}/clients/{client-uuid}/default-client-scopes/{clientScopeId}`

The system SHALL assign the scope to the client as a default scope.

#### Scenario: Success
- **WHEN** a caller puts an existing scope
- **THEN** the response is 204 and the scope is assigned

### Requirement: Remove a default client scope
`DELETE /admin/realms/{realm}/clients/{client-uuid}/default-client-scopes/{clientScopeId}`

The system SHALL remove the scope from the client's default scopes.

#### Scenario: Success
- **WHEN** a caller deletes an assigned scope
- **THEN** the response is 204

### Requirement: List optional client scopes of a client
`GET /admin/realms/{realm}/clients/{client-uuid}/optional-client-scopes`

The system SHALL return the client's optional scopes with name, id, and description.

#### Scenario: Success
- **WHEN** a caller lists
- **THEN** the response is 200 with the scopes

### Requirement: Assign a optional client scope
`PUT /admin/realms/{realm}/clients/{client-uuid}/optional-client-scopes/{clientScopeId}`

The system SHALL assign the scope to the client as a optional scope.

#### Scenario: Success
- **WHEN** a caller puts an existing scope
- **THEN** the response is 204 and the scope is assigned

### Requirement: Remove a optional client scope
`DELETE /admin/realms/{realm}/clients/{client-uuid}/optional-client-scopes/{clientScopeId}`

The system SHALL remove the scope from the client's optional scopes.

#### Scenario: Success
- **WHEN** a caller deletes an assigned scope
- **THEN** the response is 204
