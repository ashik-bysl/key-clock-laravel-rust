# protocol-mappers-of-clients Specification

## Purpose
Manage protocol mappers that add claims to tokens of one client. Backed by `src/models/protocol_mapper.rs` (column `client_id`).

## Requirements

### Requirement: List protocol mappers of a client
`GET /admin/realms/{realm}/clients/{client-uuid}/protocol-mappers/models`

The system SHALL return the protocol mappers of a client.

#### Scenario: Success
- **WHEN** a caller lists
- **THEN** the response is 200 with the mappers

#### Scenario: No mappers
- **WHEN** a client has none
- **THEN** the response is 200 with an empty list

#### Scenario: Unknown client
- **WHEN** the realm has no client with the id
- **THEN** the response is 404

### Requirement: Create a protocol mapper for a client
`POST /admin/realms/{realm}/clients/{client-uuid}/protocol-mappers/models`

The system SHALL create a mapper from the representation. The name MUST be unique within a client.

#### Scenario: Success
- **WHEN** a caller posts a valid mapper
- **THEN** the response is 201 with a `Location` header and an empty body, and the mapper exists

#### Scenario: Invalid request
- **WHEN** the body is not valid, the name or protocolMapper is missing or invalid, the protocol is unknown or differs from the protocol of the client, or the config is invalid
- **THEN** the response is 400

#### Scenario: Duplicate name
- **WHEN** the name is already used by another mapper of the owner
- **THEN** the response is 409

#### Scenario: Unknown client
- **WHEN** the realm has no client with the id
- **THEN** the response is 404

### Requirement: Create several protocol mappers for a client
`POST /admin/realms/{realm}/clients/{client-uuid}/protocol-mappers/add-models`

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

#### Scenario: Unknown client
- **WHEN** the realm has no client with the id
- **THEN** the response is 404

### Requirement: Get a protocol mapper of a client by id
`GET /admin/realms/{realm}/clients/{client-uuid}/protocol-mappers/models/{id}`

The system SHALL return the mapper with the given id.

#### Scenario: Success
- **WHEN** a caller gets an existing mapper
- **THEN** the response is 200 with the mapper

#### Scenario: Unknown mapper
- **WHEN** the owner has no protocol mapper with the id
- **THEN** the response is 404

#### Scenario: Unknown client
- **WHEN** the realm has no client with the id
- **THEN** the response is 404

### Requirement: Update a protocol mapper of a client
`PUT /admin/realms/{realm}/clients/{client-uuid}/protocol-mappers/models/{id}`

The system SHALL update the mapper from the representation.

#### Scenario: Success
- **WHEN** a caller puts a valid representation
- **THEN** the response is 204 and the changes are stored

#### Scenario: Invalid request
- **WHEN** the body is not valid, the name or protocolMapper is missing or invalid, the protocol is unknown or differs from the protocol of the client, or the config is invalid
- **THEN** the response is 400

#### Scenario: Duplicate name
- **WHEN** the name is already used by another mapper of the owner
- **THEN** the response is 409

#### Scenario: Unknown mapper
- **WHEN** the owner has no protocol mapper with the id
- **THEN** the response is 404

#### Scenario: Unknown client
- **WHEN** the realm has no client with the id
- **THEN** the response is 404

### Requirement: Delete a protocol mapper of a client
`DELETE /admin/realms/{realm}/clients/{client-uuid}/protocol-mappers/models/{id}`

The system SHALL delete the mapper.

#### Scenario: Success
- **WHEN** a caller deletes an existing mapper
- **THEN** the response is 204 and the mapper is gone with its config

#### Scenario: Unknown mapper
- **WHEN** the owner has no protocol mapper with the id
- **THEN** the response is 404

#### Scenario: Unknown client
- **WHEN** the realm has no client with the id
- **THEN** the response is 404

### Requirement: List protocol mappers of a client by protocol
`GET /admin/realms/{realm}/clients/{client-uuid}/protocol-mappers/protocol/{protocol}`

The system SHALL return the mappers of the given protocol, such as `openid-connect` or `saml`.

#### Scenario: Success
- **WHEN** a caller passes a protocol
- **THEN** the response is 200 with mappers of that protocol only

#### Scenario: Unknown client
- **WHEN** the realm has no client with the id
- **THEN** the response is 404

