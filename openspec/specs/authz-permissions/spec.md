# authz-permissions Specification

## Purpose
Manage permissions of a client's resource server and evaluate them. Backed by `src/models/resource_server_policy.rs` (permissions are stored as policies) and `src/models/resource_server_perm_ticket.rs`.

## Requirements

### Requirement: List permissions
`GET /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/permission`

The system SHALL return permissions filtered by `name`, `type`, `owner`, `resource`, `scope`, `policyId`, `resourceType`, or `permission`, paged by `first` and `max`. `fields` SHALL pick the fields returned.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the permissions

#### Scenario: Paging
- **WHEN** a caller passes `first=0&max=5`
- **THEN** the response is 200 with at most 5 entries

#### Scenario: No content
- **WHEN** no permission matches
- **THEN** the response is 204

### Requirement: Create a permission
`POST /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/permission`

The system SHALL create a permission from the representation.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 201 and the permission exists

### Requirement: Evaluate permissions
`POST /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/permission/evaluate`

**Not built.** The route is not served: it needs a policy evaluation engine.

The system SHALL evaluate permissions for the identity, resources, and scopes in the body and return the decision, without changing data.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the evaluation result

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot evaluate authorization
- **THEN** the response is 403

#### Scenario: Server failure
- **WHEN** the evaluation fails on the server
- **THEN** the response is 500

### Requirement: List permission providers
`GET /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/permission/providers`

The system SHALL return the permission provider types available.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the providers

### Requirement: Search permissions by name
`GET /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/permission/search`

The system SHALL return the permission whose name matches `name`. `fields` SHALL pick the fields returned.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the permission

#### Scenario: No content
- **WHEN** no permission has the name
- **THEN** the response is 204

#### Scenario: Bad request
- **WHEN** `name` is missing
- **THEN** the response is 400
