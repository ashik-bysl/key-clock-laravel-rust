# authz-policies Specification

## Purpose
Manage policies of a client's resource server and evaluate them. Backed by `src/models/resource_server_policy.rs`.

## Requirements

### Requirement: List policies
`GET /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/policy`

The system SHALL return policies filtered by `name`, `type`, `owner`, `resource`, `scope`, `policyId`, `resourceType`, or `permission`, paged by `first` and `max`. `fields` SHALL pick the fields returned.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the policies

#### Scenario: Paging
- **WHEN** a caller passes `first=0&max=5`
- **THEN** the response is 200 with at most 5 entries

#### Scenario: No content
- **WHEN** no policy matches
- **THEN** the response is 204

### Requirement: Create a policy
`POST /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/policy`

The system SHALL create a policy from the representation.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 201 and the policy exists

### Requirement: Evaluate policies
`POST /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/policy/evaluate`

**Not built.** The route is not served: it needs a policy evaluation engine.

The system SHALL evaluate policies for the identity, resources, and scopes in the body and return the decision, without changing data.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the evaluation result

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot evaluate authorization
- **THEN** the response is 403

#### Scenario: Server failure
- **WHEN** the evaluation fails on the server
- **THEN** the response is 500

### Requirement: List policy providers
`GET /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/policy/providers`

The system SHALL return the policy provider types available.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the providers

### Requirement: Search policies by name
`GET /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/policy/search`

The system SHALL return the policy whose name matches `name`. `fields` SHALL pick the fields returned.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the policy

#### Scenario: No content
- **WHEN** no policy has the name
- **THEN** the response is 204

#### Scenario: Bad request
- **WHEN** `name` is missing
- **THEN** the response is 400
