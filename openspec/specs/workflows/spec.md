# workflows Specification

## Purpose
Define and manage realm workflows: named, ordered steps that run on a trigger for a resource. No table or model for workflows exists yet.

## Requirements

Note: OpenAPI lists only 400 for failures on these operations. Scenarios use 400 to follow that contract. A real implementation may prefer 404 for an unknown id; if so, update `openapi.yaml` and this spec together.

### Requirement: List workflows
`GET /admin/realms/{realm}/workflows`

The system SHALL return workflows filtered by `search` (with `exact` for exact name match), paged by `first` and `max`.

#### Scenario: Success
- **WHEN** a caller lists with `search=onboard`
- **THEN** the response is 200 with matching workflows

#### Scenario: Empty result
- **WHEN** no workflow matches
- **THEN** the response is 200 with an empty list

#### Scenario: Bad request
- **WHEN** a query value is invalid
- **THEN** the response is 400

### Requirement: Create a workflow
`POST /admin/realms/{realm}/workflows`

The system SHALL create a workflow from the representation (name, trigger, schedule, concurrency, condition, steps).

#### Scenario: Success
- **WHEN** a caller posts a valid representation
- **THEN** the response is 201 and the workflow exists

#### Scenario: Bad request
- **WHEN** the representation is invalid
- **THEN** the response is 400

### Requirement: Get a workflow
`GET /admin/realms/{realm}/workflows/{id}`

The system SHALL return the workflow. With `includeId=false` it SHALL omit the id.

#### Scenario: Success
- **WHEN** a caller gets an existing workflow
- **THEN** the response is 200 with the workflow

#### Scenario: Bad request
- **WHEN** the id is invalid or unknown
- **THEN** the response is 400

### Requirement: Update a workflow
`PUT /admin/realms/{realm}/workflows/{id}`

The system SHALL update the workflow configuration. It SHALL NOT change the workflow's steps.

#### Scenario: Success
- **WHEN** a caller puts a valid representation
- **THEN** the response is 204 and the configuration is stored, steps unchanged

#### Scenario: Bad request
- **WHEN** the representation is invalid
- **THEN** the response is 400

### Requirement: Delete a workflow
`DELETE /admin/realms/{realm}/workflows/{id}`

The system SHALL delete the workflow and its configuration.

#### Scenario: Success
- **WHEN** a caller deletes an existing workflow
- **THEN** the response is 204

#### Scenario: Bad request
- **WHEN** the id is invalid or unknown
- **THEN** the response is 400

### Requirement: List scheduled workflows for a resource
`GET /admin/realms/{realm}/workflows/scheduled/{resource-id}`

The system SHALL return workflows that have scheduled steps for the resource id.

#### Scenario: Success
- **WHEN** a caller passes a resource id
- **THEN** the response is 200 with the workflows

#### Scenario: Nothing scheduled
- **WHEN** the resource has no scheduled steps
- **THEN** the response is 200 with an empty list

#### Scenario: Bad request
- **WHEN** the resource id is invalid
- **THEN** the response is 400

### Requirement: Migrate scheduled resources between steps
`POST /admin/realms/{realm}/workflows/migrate`

The system SHALL move resources scheduled at step `from` to step `to`, in the same or another workflow.

#### Scenario: Success
- **WHEN** a caller passes valid `from` and `to` step ids
- **THEN** the response is 204 and the resources are scheduled at the new step

#### Scenario: Bad request
- **WHEN** `from` or `to` is missing or unknown
- **THEN** the response is 400
