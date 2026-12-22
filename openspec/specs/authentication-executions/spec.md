# authentication-executions Specification

## Purpose
Manage the executions (steps) inside authentication flows and their order. Backed by `src/models/authentication_execution.rs`.

## Requirements

### Requirement: List executions of a flow
`GET /admin/realms/{realm}/authentication/flows/{flowAlias}/executions`

The system SHALL return the flow's executions in priority order, with their nesting level.

#### Scenario: Success
- **WHEN** a caller sends a valid request
- **THEN** the response is 200 with the executions

### Requirement: Update executions of a flow
`PUT /admin/realms/{realm}/authentication/flows/{flowAlias}/executions`

The system SHALL update the requirement and priority of an execution of the flow, from the body.

#### Scenario: Success
- **WHEN** a caller sends a valid request
- **THEN** the response is 204 and the execution changes

#### Scenario: Conflict
- **WHEN** the update clashes with the flow's current state
- **THEN** the response is 409

### Requirement: Add an execution to a flow
`POST /admin/realms/{realm}/authentication/flows/{flowAlias}/executions/execution`

The system SHALL add an execution for the authenticator provider named in the body to the flow.

#### Scenario: Success
- **WHEN** a caller sends a valid request
- **THEN** the response is 201 and the execution is in the flow

### Requirement: Add a sub-flow to a flow
`POST /admin/realms/{realm}/authentication/flows/{flowAlias}/executions/flow`

The system SHALL add a new sub-flow, with its execution, to the existing flow. The sub-flow alias MUST be unique.

#### Scenario: Success
- **WHEN** a caller sends a valid request
- **THEN** the response is 201 and the sub-flow exists

#### Scenario: Conflict
- **WHEN** the sub-flow alias is already used
- **THEN** the response is 409

### Requirement: Add an execution
`POST /admin/realms/{realm}/authentication/executions`

The system SHALL add a new authentication execution from the representation.

#### Scenario: Success
- **WHEN** a caller sends a valid request
- **THEN** the response is 201 and the execution exists

### Requirement: Get an execution
`GET /admin/realms/{realm}/authentication/executions/{executionId}`

The system SHALL return the execution with the given id.

#### Scenario: Success
- **WHEN** a caller sends a valid request
- **THEN** the response is 200 with the execution

### Requirement: Delete an execution
`DELETE /admin/realms/{realm}/authentication/executions/{executionId}`

The system SHALL delete the execution.

#### Scenario: Success
- **WHEN** a caller sends a valid request
- **THEN** the response is 204 and the execution is gone

### Requirement: Raise execution priority
`POST /admin/realms/{realm}/authentication/executions/{executionId}/raise-priority`

The system SHALL move the execution one place earlier within its flow.

#### Scenario: Success
- **WHEN** a caller sends a valid request
- **THEN** the response is 204 and the execution runs earlier

### Requirement: Lower execution priority
`POST /admin/realms/{realm}/authentication/executions/{executionId}/lower-priority`

The system SHALL move the execution one place later within its flow.

#### Scenario: Success
- **WHEN** a caller sends a valid request
- **THEN** the response is 204 and the execution runs later

### Requirement: Create execution config
`POST /admin/realms/{realm}/authentication/executions/{executionId}/config`

The system SHALL create a configuration for the execution and link it.

#### Scenario: Success
- **WHEN** a caller sends a valid request
- **THEN** the response is 201 and the config is linked

#### Scenario: Conflict
- **WHEN** the execution already has a config with that alias
- **THEN** the response is 409

### Requirement: Get execution config
`GET /admin/realms/{realm}/authentication/executions/{executionId}/config/{id}`

The system SHALL return the configuration linked to the execution.

#### Scenario: Success
- **WHEN** a caller sends a valid request
- **THEN** the response is 200 with the config
