# protocol-mappers-of-client-scopes Specification

## Purpose
Manage protocol mappers that add claims to tokens of a client scope. Backed by `src/models/protocol_mapper.rs` (column `client_scope_id`). The `/client-templates` paths are a legacy alias with identical behaviour.

## Requirements

### Requirement: List protocol mappers of a client scope
`GET /admin/realms/{realm}/client-scopes/{client-scope-id}/protocol-mappers/models`

The system SHALL return the protocol mappers of a client scope.

#### Scenario: Success
- **WHEN** a caller lists
- **THEN** the response is 200 with the mappers

#### Scenario: No mappers
- **WHEN** a client scope has none
- **THEN** the response is 200 with an empty list

#### Scenario: Unknown client scope
- **WHEN** the realm has no client scope with the id
- **THEN** the response is 404

### Requirement: Create a protocol mapper for a client scope
`POST /admin/realms/{realm}/client-scopes/{client-scope-id}/protocol-mappers/models`

The system SHALL create a mapper from the representation. The name MUST be unique within a client scope.

#### Scenario: Success
- **WHEN** a caller posts a valid mapper
- **THEN** the response is 201 with a `Location` header and an empty body, and the mapper exists

#### Scenario: Invalid request
- **WHEN** the body is not valid, the name or protocolMapper is missing or invalid, the protocol is unknown or differs from the protocol of the client scope, or the config is invalid
- **THEN** the response is 400

#### Scenario: Duplicate name
- **WHEN** the name is already used by another mapper of the owner
- **THEN** the response is 409

#### Scenario: Unknown client scope
- **WHEN** the realm has no client scope with the id
- **THEN** the response is 404

### Requirement: Create several protocol mappers for a client scope
`POST /admin/realms/{realm}/client-scopes/{client-scope-id}/protocol-mappers/add-models`

The system SHALL create all mappers in the posted list.

#### Scenario: Success
- **WHEN** a caller posts a list of mappers
- **THEN** the response is 204 and all mappers exist, or none when any entry fails

#### Scenario: Invalid request
- **WHEN** the body is not a list of at most 100 valid mappers
- **THEN** the response is 400

#### Scenario: Duplicate name
- **WHEN** a name is used twice in the list or by a mapper of the owner
- **THEN** the response is 409 and no mapper is stored

#### Scenario: Unknown client scope
- **WHEN** the realm has no client scope with the id
- **THEN** the response is 404

### Requirement: Get a protocol mapper of a client scope by id
`GET /admin/realms/{realm}/client-scopes/{client-scope-id}/protocol-mappers/models/{id}`

The system SHALL return the mapper with the given id.

#### Scenario: Success
- **WHEN** a caller gets an existing mapper
- **THEN** the response is 200 with the mapper

#### Scenario: Unknown mapper
- **WHEN** the owner has no protocol mapper with the id
- **THEN** the response is 404

#### Scenario: Unknown client scope
- **WHEN** the realm has no client scope with the id
- **THEN** the response is 404

### Requirement: Update a protocol mapper of a client scope
`PUT /admin/realms/{realm}/client-scopes/{client-scope-id}/protocol-mappers/models/{id}`

The system SHALL update the mapper from the representation.

#### Scenario: Success
- **WHEN** a caller puts a valid representation
- **THEN** the response is 204 and the changes are stored

#### Scenario: Invalid request
- **WHEN** the body is not valid, the name or protocolMapper is missing or invalid, the protocol is unknown or differs from the protocol of the client scope, or the config is invalid
- **THEN** the response is 400

#### Scenario: Duplicate name
- **WHEN** the name is already used by another mapper of the owner
- **THEN** the response is 409

#### Scenario: Unknown mapper
- **WHEN** the owner has no protocol mapper with the id
- **THEN** the response is 404

#### Scenario: Unknown client scope
- **WHEN** the realm has no client scope with the id
- **THEN** the response is 404

### Requirement: Delete a protocol mapper of a client scope
`DELETE /admin/realms/{realm}/client-scopes/{client-scope-id}/protocol-mappers/models/{id}`

The system SHALL delete the mapper.

#### Scenario: Success
- **WHEN** a caller deletes an existing mapper
- **THEN** the response is 204 and the mapper is gone with its config

#### Scenario: Unknown mapper
- **WHEN** the owner has no protocol mapper with the id
- **THEN** the response is 404

#### Scenario: Unknown client scope
- **WHEN** the realm has no client scope with the id
- **THEN** the response is 404

### Requirement: List protocol mappers of a client scope by protocol
`GET /admin/realms/{realm}/client-scopes/{client-scope-id}/protocol-mappers/protocol/{protocol}`

The system SHALL return the mappers of the given protocol, such as `openid-connect` or `saml`.

#### Scenario: Success
- **WHEN** a caller passes a protocol
- **THEN** the response is 200 with mappers of that protocol only

#### Scenario: Unknown client scope
- **WHEN** the realm has no client scope with the id
- **THEN** the response is 404

### Requirement: List protocol mappers of a client scope (legacy alias)
`GET /admin/realms/{realm}/client-templates/{client-scope-id}/protocol-mappers/models`

The system SHALL return the protocol mappers of a client scope.

#### Scenario: Success
- **WHEN** a caller lists
- **THEN** the response is 200 with the mappers

#### Scenario: No mappers
- **WHEN** a client scope has none
- **THEN** the response is 200 with an empty list

#### Scenario: Unknown client scope
- **WHEN** the realm has no client scope with the id
- **THEN** the response is 404

### Requirement: Create a protocol mapper for a client scope (legacy alias)
`POST /admin/realms/{realm}/client-templates/{client-scope-id}/protocol-mappers/models`

The system SHALL create a mapper from the representation. The name MUST be unique within a client scope.

#### Scenario: Success
- **WHEN** a caller posts a valid mapper
- **THEN** the response is 201 with a `Location` header and an empty body, and the mapper exists

#### Scenario: Invalid request
- **WHEN** the body is not valid, the name or protocolMapper is missing or invalid, the protocol is unknown or differs from the protocol of the client scope, or the config is invalid
- **THEN** the response is 400

#### Scenario: Duplicate name
- **WHEN** the name is already used by another mapper of the owner
- **THEN** the response is 409

#### Scenario: Unknown client scope
- **WHEN** the realm has no client scope with the id
- **THEN** the response is 404

### Requirement: Create several protocol mappers for a client scope (legacy alias)
`POST /admin/realms/{realm}/client-templates/{client-scope-id}/protocol-mappers/add-models`

The system SHALL create all mappers in the posted list.

#### Scenario: Success
- **WHEN** a caller posts a list of mappers
- **THEN** the response is 204 and all mappers exist, or none when any entry fails

#### Scenario: Invalid request
- **WHEN** the body is not a list of at most 100 valid mappers
- **THEN** the response is 400

#### Scenario: Duplicate name
- **WHEN** a name is used twice in the list or by a mapper of the owner
- **THEN** the response is 409 and no mapper is stored

#### Scenario: Unknown client scope
- **WHEN** the realm has no client scope with the id
- **THEN** the response is 404

### Requirement: Get a protocol mapper of a client scope by id (legacy alias)
`GET /admin/realms/{realm}/client-templates/{client-scope-id}/protocol-mappers/models/{id}`

The system SHALL return the mapper with the given id.

#### Scenario: Success
- **WHEN** a caller gets an existing mapper
- **THEN** the response is 200 with the mapper

#### Scenario: Unknown mapper
- **WHEN** the owner has no protocol mapper with the id
- **THEN** the response is 404

#### Scenario: Unknown client scope
- **WHEN** the realm has no client scope with the id
- **THEN** the response is 404

### Requirement: Update a protocol mapper of a client scope (legacy alias)
`PUT /admin/realms/{realm}/client-templates/{client-scope-id}/protocol-mappers/models/{id}`

The system SHALL update the mapper from the representation.

#### Scenario: Success
- **WHEN** a caller puts a valid representation
- **THEN** the response is 204 and the changes are stored

#### Scenario: Invalid request
- **WHEN** the body is not valid, the name or protocolMapper is missing or invalid, the protocol is unknown or differs from the protocol of the client scope, or the config is invalid
- **THEN** the response is 400

#### Scenario: Duplicate name
- **WHEN** the name is already used by another mapper of the owner
- **THEN** the response is 409

#### Scenario: Unknown mapper
- **WHEN** the owner has no protocol mapper with the id
- **THEN** the response is 404

#### Scenario: Unknown client scope
- **WHEN** the realm has no client scope with the id
- **THEN** the response is 404

### Requirement: Delete a protocol mapper of a client scope (legacy alias)
`DELETE /admin/realms/{realm}/client-templates/{client-scope-id}/protocol-mappers/models/{id}`

The system SHALL delete the mapper.

#### Scenario: Success
- **WHEN** a caller deletes an existing mapper
- **THEN** the response is 204 and the mapper is gone with its config

#### Scenario: Unknown mapper
- **WHEN** the owner has no protocol mapper with the id
- **THEN** the response is 404

#### Scenario: Unknown client scope
- **WHEN** the realm has no client scope with the id
- **THEN** the response is 404

### Requirement: List protocol mappers of a client scope by protocol (legacy alias)
`GET /admin/realms/{realm}/client-templates/{client-scope-id}/protocol-mappers/protocol/{protocol}`

The system SHALL return the mappers of the given protocol, such as `openid-connect` or `saml`.

#### Scenario: Success
- **WHEN** a caller passes a protocol
- **THEN** the response is 200 with mappers of that protocol only

#### Scenario: Unknown client scope
- **WHEN** the realm has no client scope with the id
- **THEN** the response is 404

