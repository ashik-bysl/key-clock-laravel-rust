# authz-resources Specification

## Purpose
Manage protected resources of a client's resource server. Backed by `src/models/resource_server_resource.rs` and `src/models/resource_attribute.rs`.

## Requirements

### Requirement: List resources
`GET /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/resource`

The system SHALL return resources filtered by `name`, `exactName`, `uri`, `matchingUri`, `owner`, `type`, `scope`, or `_id`, paged by `first` and `max`. With `deep=true` it SHALL include full detail.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the resources

#### Scenario: Paging
- **WHEN** a caller passes `first=0&max=5`
- **THEN** the response is 200 with at most 5 entries

### Requirement: Create a resource
`POST /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/resource`

The system SHALL create a resource from the representation.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 201 and the resource exists

#### Scenario: Bad request
- **WHEN** the representation is invalid
- **THEN** the response is 400

### Requirement: Search resources by name
`GET /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/resource/search`

The system SHALL return the resource whose name matches `name`.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the resource

#### Scenario: Bad request
- **WHEN** `name` is missing
- **THEN** the response is 400

#### Scenario: No content
- **WHEN** no resource has the name
- **THEN** the response is 204

### Requirement: Get a resource
`GET /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/resource/{resource-id}`

The system SHALL return the resource with the given id.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the resource

#### Scenario: Unknown target
- **WHEN** the resource does not exist
- **THEN** the response is 404

### Requirement: Update a resource
`PUT /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/resource/{resource-id}`

The system SHALL update the resource from the representation.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the changes are stored

#### Scenario: Unknown target
- **WHEN** the resource does not exist
- **THEN** the response is 404

### Requirement: Delete a resource
`DELETE /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/resource/{resource-id}`

The system SHALL delete the resource and the permissions that only apply to it.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the resource is gone

#### Scenario: Unknown target
- **WHEN** the resource does not exist
- **THEN** the response is 404

### Requirement: Get resource attributes
`GET /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/resource/{resource-id}/attributes`

The system SHALL return the resource's attributes.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with a map of attributes

### Requirement: List permissions of a resource
`GET /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/resource/{resource-id}/permissions`

The system SHALL return the permissions that apply to the resource.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the permissions

#### Scenario: Unknown target
- **WHEN** the resource does not exist
- **THEN** the response is 404

### Requirement: List scopes of a resource
`GET /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/resource/{resource-id}/scopes`

The system SHALL return the scopes attached to the resource.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the scopes

#### Scenario: Unknown target
- **WHEN** the resource does not exist
- **THEN** the response is 404
