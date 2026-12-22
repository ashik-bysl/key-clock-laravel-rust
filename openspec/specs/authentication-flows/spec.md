# authentication-flows Specification

## Purpose
Create, copy, change, and delete authentication flows of a realm. Backed by `src/models/authentication_flow.rs`. Built-in flows SHALL NOT be deleted.

## Requirements

### Requirement: List authentication flows
`GET /admin/realms/{realm}/authentication/flows`

The system SHALL return the realm's authentication flows.

#### Scenario: Success
- **WHEN** a caller sends a valid request
- **THEN** the response is 200 with the flows

### Requirement: Create an authentication flow
`POST /admin/realms/{realm}/authentication/flows`

The system SHALL create a flow from the representation. The alias MUST be unique in the realm.

#### Scenario: Success
- **WHEN** a caller sends a valid request
- **THEN** the response is 201 and the flow exists

#### Scenario: Conflict
- **WHEN** the alias is already used
- **THEN** the response is 409

### Requirement: Copy an authentication flow
`POST /admin/realms/{realm}/authentication/flows/{flowAlias}/copy`

The system SHALL copy the flow, with its executions, under the new name in the body.

#### Scenario: Success
- **WHEN** a caller sends a valid request
- **THEN** the response is 201 and the copy exists

#### Scenario: Conflict
- **WHEN** the new name is already used
- **THEN** the response is 409

### Requirement: Get an authentication flow by id
`GET /admin/realms/{realm}/authentication/flows/{id}`

The system SHALL return the flow with the given id.

#### Scenario: Success
- **WHEN** a caller sends a valid request
- **THEN** the response is 200 with the flow

### Requirement: Update an authentication flow
`PUT /admin/realms/{realm}/authentication/flows/{id}`

The system SHALL update the flow's alias, description, or type.

#### Scenario: Success
- **WHEN** a caller sends a valid request
- **THEN** the response is 204 and the changes are stored

#### Scenario: Conflict
- **WHEN** the new alias belongs to another flow
- **THEN** the response is 409

### Requirement: Delete an authentication flow
`DELETE /admin/realms/{realm}/authentication/flows/{id}`

The system SHALL delete the flow and its executions.

#### Scenario: Success
- **WHEN** a caller sends a valid request
- **THEN** the response is 204 and the flow is gone
