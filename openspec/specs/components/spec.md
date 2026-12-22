# components Specification

## Purpose
Manage realm components such as user storage providers and key providers. Backed by `src/models/component.rs` and `src/models/component_config.rs`. Secret config values SHALL be masked in responses.

## Requirements

### Requirement: List components
`GET /admin/realms/{realm}/components`

The system SHALL return components of the realm, filtered by `name`, `parent`, `providerId`, or `type`.

#### Scenario: Success
- **WHEN** a caller lists with `type=org.keycloak.keys.KeyProvider`
- **THEN** the response is 200 with matching components

#### Scenario: Empty result
- **WHEN** no component matches
- **THEN** the response is 200 with an empty list

### Requirement: Create a component
`POST /admin/realms/{realm}/components`

The system SHALL create a component from the representation.

#### Scenario: Success
- **WHEN** a caller posts a valid representation
- **THEN** the response is 200 and the component exists

### Requirement: Get a component
`GET /admin/realms/{realm}/components/{id}`

The system SHALL return the component with the given id.

#### Scenario: Success
- **WHEN** a caller gets an existing component
- **THEN** the response is 200 with the component

### Requirement: Update a component
`PUT /admin/realms/{realm}/components/{id}`

The system SHALL update the component from the representation.

#### Scenario: Success
- **WHEN** a caller puts a valid representation
- **THEN** the response is 200 and the changes are stored

### Requirement: Delete a component
`DELETE /admin/realms/{realm}/components/{id}`

The system SHALL delete the component and its config.

#### Scenario: Success
- **WHEN** a caller deletes an existing component
- **THEN** the response is 204

### Requirement: List sub-component types
`GET /admin/realms/{realm}/components/{id}/sub-component-types`

The system SHALL list the sub-component types that can be configured under the component, filtered by `type`.

#### Scenario: Success
- **WHEN** a caller passes `type`
- **THEN** the response is 200 with the available types
