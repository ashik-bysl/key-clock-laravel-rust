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

### Requirement: Create a protocol mapper for a client
`POST /admin/realms/{realm}/clients/{client-uuid}/protocol-mappers/models`

The system SHALL create a mapper from the representation. The name MUST be unique within a client.

#### Scenario: Success
- **WHEN** a caller posts a valid mapper
- **THEN** the response is 201 and the mapper exists

#### Scenario: Duplicate name
- **WHEN** the name is already used by another mapper of the owner
- **THEN** the response is 409

### Requirement: Create several protocol mappers for a client
`POST /admin/realms/{realm}/clients/{client-uuid}/protocol-mappers/add-models`

The system SHALL create all mappers in the posted list.

#### Scenario: Success
- **WHEN** a caller posts a list of mappers
- **THEN** the response is 204 and all mappers exist

### Requirement: Get a protocol mapper of a client by id
`GET /admin/realms/{realm}/clients/{client-uuid}/protocol-mappers/models/{id}`

The system SHALL return the mapper with the given id.

#### Scenario: Success
- **WHEN** a caller gets an existing mapper
- **THEN** the response is 200 with the mapper

### Requirement: Update a protocol mapper of a client
`PUT /admin/realms/{realm}/clients/{client-uuid}/protocol-mappers/models/{id}`

The system SHALL update the mapper from the representation.

#### Scenario: Success
- **WHEN** a caller puts a valid representation
- **THEN** the response is 204 and the changes are stored

### Requirement: Delete a protocol mapper of a client
`DELETE /admin/realms/{realm}/clients/{client-uuid}/protocol-mappers/models/{id}`

The system SHALL delete the mapper.

#### Scenario: Success
- **WHEN** a caller deletes an existing mapper
- **THEN** the response is 204 and the mapper is gone

### Requirement: List protocol mappers of a client by protocol
`GET /admin/realms/{realm}/clients/{client-uuid}/protocol-mappers/protocol/{protocol}`

The system SHALL return the mappers of the given protocol, such as `openid-connect` or `saml`.

#### Scenario: Success
- **WHEN** a caller passes a protocol
- **THEN** the response is 200 with mappers of that protocol only
