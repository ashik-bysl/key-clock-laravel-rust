# identity-provider-mappers Specification

## Purpose
Map attributes and roles from an external identity provider to local users. Backed by `src/models/identity_provider_mapper.rs`.

## Requirements

### Requirement: List mapper types of a provider
`GET /admin/realms/{realm}/identity-provider/instances/{alias}/mapper-types`

The system SHALL return the mapper types the provider supports.

#### Scenario: Success
- **WHEN** a caller lists
- **THEN** the response is 200 with the types

### Requirement: List mappers of a provider
`GET /admin/realms/{realm}/identity-provider/instances/{alias}/mappers`

The system SHALL return the mappers of the provider.

#### Scenario: Success
- **WHEN** a caller lists
- **THEN** the response is 200 with the mappers

#### Scenario: No mappers
- **WHEN** the provider has none
- **THEN** the response is 200 with an empty list

### Requirement: Add a mapper to a provider
`POST /admin/realms/{realm}/identity-provider/instances/{alias}/mappers`

The system SHALL create a mapper from the representation.

#### Scenario: Success
- **WHEN** a caller posts a valid mapper
- **THEN** the response is 200 with the created mapper

### Requirement: Get a provider mapper by id
`GET /admin/realms/{realm}/identity-provider/instances/{alias}/mappers/{id}`

The system SHALL return the mapper with the given id.

#### Scenario: Success
- **WHEN** a caller gets an existing mapper
- **THEN** the response is 200 with the mapper

### Requirement: Update a provider mapper
`PUT /admin/realms/{realm}/identity-provider/instances/{alias}/mappers/{id}`

The system SHALL update the mapper from the representation.

#### Scenario: Success
- **WHEN** a caller puts a valid representation
- **THEN** the response is 204 and the changes are stored

### Requirement: Delete a provider mapper
`DELETE /admin/realms/{realm}/identity-provider/instances/{alias}/mappers/{id}`

The system SHALL delete the mapper.

#### Scenario: Success
- **WHEN** a caller deletes an existing mapper
- **THEN** the response is 204 and the mapper is gone
