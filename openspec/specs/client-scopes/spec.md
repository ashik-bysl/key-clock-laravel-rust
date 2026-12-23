# client-scopes Specification

## Purpose
Create, read, change, and delete client scopes of a realm. Backed by `src/models/client_scope.rs`. The `/client-templates` paths are a legacy alias with identical behaviour.

## Requirements

### Requirement: List client scopes
`GET /admin/realms/{realm}/client-scopes`

The system SHALL return the client scopes of the realm.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the scopes

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view client scopes
- **THEN** the response is 403

### Requirement: Create a client scope
`POST /admin/realms/{realm}/client-scopes`

The system SHALL create a client scope from the representation. The name MUST be unique in the realm.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 201 with a `Location` header and an empty body, and the scope exists

#### Scenario: Invalid request
- **WHEN** the body is not a JSON object, the name is missing or invalid, the protocol is not `openid-connect` or `saml`, or a description, id or attribute is invalid
- **THEN** the response is 400

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage client scopes
- **THEN** the response is 403

#### Scenario: Duplicate name
- **WHEN** another client scope of the realm has the name, or a created scope uses an id already taken
- **THEN** the response is 409

### Requirement: Get a client scope
`GET /admin/realms/{realm}/client-scopes/{client-scope-id}`

The system SHALL return the client scope.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the scope

#### Scenario: Unknown scope
- **WHEN** the realm has no client scope with the id
- **THEN** the response is 404

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view client scopes
- **THEN** the response is 403

### Requirement: Update a client scope
`PUT /admin/realms/{realm}/client-scopes/{client-scope-id}`

The system SHALL update the client scope from the representation.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the changes are stored

#### Scenario: Invalid request
- **WHEN** the representation is invalid
- **THEN** the response is 400

#### Scenario: Unknown scope
- **WHEN** the realm has no client scope with the id
- **THEN** the response is 404

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage client scopes
- **THEN** the response is 403

#### Scenario: Duplicate name
- **WHEN** another client scope of the realm has the name, or a created scope uses an id already taken
- **THEN** the response is 409

### Requirement: Delete a client scope
`DELETE /admin/realms/{realm}/client-scopes/{client-scope-id}`

The system SHALL delete the client scope.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the scope no longer exists, with its attributes, mappers, role mappings and every assignment to a client, realm default or user consent

#### Scenario: Unknown scope
- **WHEN** the realm has no client scope with the id
- **THEN** the response is 404

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage client scopes
- **THEN** the response is 403

#### Scenario: Server failure
- **WHEN** the scope cannot be removed
- **THEN** the response is 500

### Requirement: List client scopes via the legacy alias
`GET /admin/realms/{realm}/client-templates`

The system SHALL return the client scopes of the realm (legacy alias of `/client-scopes`).

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the scopes

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view client scopes
- **THEN** the response is 403

### Requirement: Create a client scope via the legacy alias
`POST /admin/realms/{realm}/client-templates`

The system SHALL create a client scope from the representation. The name MUST be unique in the realm (legacy alias of `/client-scopes`).

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 201 with a `Location` header and an empty body, and the scope exists

#### Scenario: Invalid request
- **WHEN** the body is not a JSON object, the name is missing or invalid, the protocol is not `openid-connect` or `saml`, or a description, id or attribute is invalid
- **THEN** the response is 400

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage client scopes
- **THEN** the response is 403

#### Scenario: Duplicate name
- **WHEN** another client scope of the realm has the name, or a created scope uses an id already taken
- **THEN** the response is 409

### Requirement: Get a client scope via the legacy alias
`GET /admin/realms/{realm}/client-templates/{client-scope-id}`

The system SHALL return the client scope (legacy alias of `/client-scopes`).

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the scope

#### Scenario: Unknown scope
- **WHEN** the realm has no client scope with the id
- **THEN** the response is 404

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view client scopes
- **THEN** the response is 403

### Requirement: Update a client scope via the legacy alias
`PUT /admin/realms/{realm}/client-templates/{client-scope-id}`

The system SHALL update the client scope from the representation (legacy alias of `/client-scopes`).

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the changes are stored

#### Scenario: Invalid request
- **WHEN** the representation is invalid
- **THEN** the response is 400

#### Scenario: Unknown scope
- **WHEN** the realm has no client scope with the id
- **THEN** the response is 404

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage client scopes
- **THEN** the response is 403

#### Scenario: Duplicate name
- **WHEN** another client scope of the realm has the name, or a created scope uses an id already taken
- **THEN** the response is 409

### Requirement: Delete a client scope via the legacy alias
`DELETE /admin/realms/{realm}/client-templates/{client-scope-id}`

The system SHALL delete the client scope (legacy alias of `/client-scopes`).

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the scope no longer exists, with its attributes, mappers, role mappings and every assignment to a client, realm default or user consent

#### Scenario: Unknown scope
- **WHEN** the realm has no client scope with the id
- **THEN** the response is 404

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage client scopes
- **THEN** the response is 403

#### Scenario: Server failure
- **WHEN** the scope cannot be removed
- **THEN** the response is 500
