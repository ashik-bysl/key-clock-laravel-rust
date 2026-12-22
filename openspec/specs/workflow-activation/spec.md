# workflow-activation Specification

## Purpose
Turn a workflow on or off for one resource, such as a user. No table or model for workflows exists yet.

## Requirements

Note: OpenAPI lists only 400 for failures on these operations. Scenarios use 400 to follow that contract. A 404 for an unknown id may be more correct; decide before building.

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

The system SHALL deactivate the workflow for the resource. Whether its scheduled steps are cancelled is not stated in OpenAPI; assumed yes.

#### Scenario: Success
- **WHEN** a caller deactivates an active workflow
- **THEN** the response is 204 and the workflow no longer applies to the resource

#### Scenario: Bad request
- **WHEN** the workflow, type, or resource is invalid
- **THEN** the response is 400
