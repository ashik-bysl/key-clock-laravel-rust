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

#### Scenario: Protocol
- **WHEN** a caller lists
- **THEN** only scopes of the client's protocol are returned, a missing protocol counting as `openid-connect`, ordered by name then id

#### Scenario: Unknown client
- **WHEN** the realm exists but the client does not, or belongs to another realm
- **THEN** the response is 404 `Client not found.`

### Requirement: List default client scopes of a client
`GET /admin/realms/{realm}/clients/{client-uuid}/default-client-scopes`

The system SHALL return the client's default scopes with name, id, and description.

#### Scenario: Success
- **WHEN** a caller lists
- **THEN** the response is 200 with the scopes

#### Scenario: Shape
- **WHEN** a caller lists
- **THEN** each scope is `{id, name, protocol, description}`, `description` left out when empty, in the same name then id order as the available list

#### Scenario: Protocol changed after assigning
- **WHEN** the client or the scope changed protocol so that they no longer match
- **THEN** the row stays stored but the scope is left out of the list, and it returns when the protocols match again

#### Scenario: Unknown client
- **WHEN** the realm exists but the client does not, or belongs to another realm
- **THEN** the response is 404 `Client not found.`

### Requirement: Assign a default client scope
`PUT /admin/realms/{realm}/clients/{client-uuid}/default-client-scopes/{clientScopeId}`

The system SHALL assign the scope to the client as a default scope.

#### Scenario: Success
- **WHEN** a caller puts an existing scope
- **THEN** the response is 204 and the scope is assigned

#### Scenario: Repeated or switched
- **WHEN** a caller puts a scope the client already has, as default or as optional
- **THEN** the response is 204 and the client has the scope once, as default

#### Scenario: Protocol mismatch
- **WHEN** the scope's protocol differs from the client's, a missing protocol counting as `openid-connect`
- **THEN** the response is 400 `Protocol does not match the client.` and nothing is stored

#### Scenario: Unknown client or scope
- **WHEN** the client or the scope does not exist or belongs to another realm
- **THEN** the response is 404 `Client not found.` or `Client scope not found.`

### Requirement: Remove a default client scope
`DELETE /admin/realms/{realm}/clients/{client-uuid}/default-client-scopes/{clientScopeId}`

The system SHALL remove the scope from the client's default scopes.

#### Scenario: Success
- **WHEN** a caller deletes an assigned scope
- **THEN** the response is 204

#### Scenario: Not assigned with this flag
- **WHEN** the client does not have the scope, or has it as the other kind
- **THEN** the response is 404 `Client scope not assigned.` and nothing changes

#### Scenario: Unknown client or scope
- **WHEN** the client or the scope does not exist or belongs to another realm
- **THEN** the response is 404 `Client not found.` or `Client scope not found.`

### Requirement: List optional client scopes of a client
`GET /admin/realms/{realm}/clients/{client-uuid}/optional-client-scopes`

The system SHALL return the client's optional scopes with name, id, and description.

#### Scenario: Success
- **WHEN** a caller lists
- **THEN** the response is 200 with the scopes

#### Scenario: Shape
- **WHEN** a caller lists
- **THEN** each scope is `{id, name, protocol, description}`, `description` left out when empty, in the same name then id order as the available list

#### Scenario: Protocol changed after assigning
- **WHEN** the client or the scope changed protocol so that they no longer match
- **THEN** the row stays stored but the scope is left out of the list, and it returns when the protocols match again

#### Scenario: Unknown client
- **WHEN** the realm exists but the client does not, or belongs to another realm
- **THEN** the response is 404 `Client not found.`

### Requirement: Assign a optional client scope
`PUT /admin/realms/{realm}/clients/{client-uuid}/optional-client-scopes/{clientScopeId}`

The system SHALL assign the scope to the client as a optional scope.

#### Scenario: Success
- **WHEN** a caller puts an existing scope
- **THEN** the response is 204 and the scope is assigned

#### Scenario: Repeated or switched
- **WHEN** a caller puts a scope the client already has, as optional or as default
- **THEN** the response is 204 and the client has the scope once, as optional

#### Scenario: Protocol mismatch
- **WHEN** the scope's protocol differs from the client's, a missing protocol counting as `openid-connect`
- **THEN** the response is 400 `Protocol does not match the client.` and nothing is stored

#### Scenario: Unknown client or scope
- **WHEN** the client or the scope does not exist or belongs to another realm
- **THEN** the response is 404 `Client not found.` or `Client scope not found.`

### Requirement: Remove a optional client scope
`DELETE /admin/realms/{realm}/clients/{client-uuid}/optional-client-scopes/{clientScopeId}`

The system SHALL remove the scope from the client's optional scopes.

#### Scenario: Success
- **WHEN** a caller deletes an assigned scope
- **THEN** the response is 204

#### Scenario: Not assigned with this flag
- **WHEN** the client does not have the scope, or has it as the other kind
- **THEN** the response is 404 `Client scope not assigned.` and nothing changes

#### Scenario: Unknown client or scope
- **WHEN** the client or the scope does not exist or belongs to another realm
- **THEN** the response is 404 `Client not found.` or `Client scope not found.`
