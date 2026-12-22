# workflow-activation Specification

## Purpose
Turn a workflow on or off for one resource, such as a user. No model exists yet for workflows.

## Requirements

### Requirement: Activate a workflow for a resource
`POST /admin/realms/{realm}/workflows/{id}/activate/{type}/{resourceId}`

The system SHALL activate the workflow for the resource of the given type. With `notBefore` it SHALL delay the first step until that time.

#### Scenario: Success
- **WHEN** a caller activates a workflow
- **THEN** the response is 204 and the resource is in the workflow

#### Scenario: Delayed start
- **WHEN** `notBefore` is set
- **THEN** the response is 204 and the first step runs no earlier than that time

#### Scenario: Bad request
- **WHEN** the workflow, type, or resource is invalid
- **THEN** the response is 400

### Requirement: Deactivate a workflow for a resource
`POST /admin/realms/{realm}/workflows/{id}/deactivate/{type}/{resourceId}`

The system SHALL deactivate the workflow for the resource and cancel its scheduled steps.

#### Scenario: Success
- **WHEN** a caller deactivates an active workflow
- **THEN** the response is 204 and no step stays scheduled

#### Scenario: Bad request
- **WHEN** the workflow, type, or resource is invalid
- **THEN** the response is 400
