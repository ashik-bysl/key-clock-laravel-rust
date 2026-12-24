# resource-server Specification

## Purpose
Read and change a client's authorization services settings and import a full configuration. Backed by `src/models/resource_server.rs`. The client MUST have authorization enabled: `authorizationServicesEnabled` on the client creates the resource server, and turning it off removes it with everything under it. A public or bearer-only client cannot have one (400 `Authorization services need a confidential client.`).

## Requirements

### Requirement: Get resource server
`GET /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server`

The system SHALL return the client's resource server configuration.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the resource server

#### Scenario: Shape
- **WHEN** a caller gets the resource server
- **THEN** the body is `{id, clientId, name, allowRemoteResourceManagement, policyEnforcementMode, decisionStrategy}`, `id` the client uuid, `clientId` and `name` the client's `clientId`, `policyEnforcementMode` one of `ENFORCING`, `PERMISSIVE`, `DISABLED` and `decisionStrategy` one of `AFFIRMATIVE`, `UNANIMOUS`, `CONSENSUS`

#### Scenario: No resource server
- **WHEN** the client exists but authorization services are not enabled
- **THEN** the response is 404 `Resource server not found.`

#### Scenario: Unknown client
- **WHEN** the client does not exist in the realm
- **THEN** the response is 404 `Client not found.`

### Requirement: Update resource server
`PUT /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server`

The system SHALL update the resource server's policy enforcement mode and decision strategy.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the settings are stored

#### Scenario: Partial update
- **WHEN** the body leaves out `allowRemoteResourceManagement`, `policyEnforcementMode` or `decisionStrategy`
- **THEN** the stored value is kept, and other fields of the body are ignored

#### Scenario: Invalid body
- **WHEN** the body is not an object, a flag is not a boolean, or an enum is not one of its names in capitals
- **THEN** the response is 400 and nothing changes

#### Scenario: No resource server
- **WHEN** the client has no resource server
- **THEN** the response is 404 `Resource server not found.`

### Requirement: Import resource server config
`POST /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/import`

**Not built.** The route is not served: it needs a bulk importer of resources, scopes, policies and permissions.

The system SHALL import resources, scopes, policies, and permissions from the body into the resource server.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the imported items exist

### Requirement: Get resource server settings
`GET /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/settings`

The system SHALL return the resource server's exportable settings, with its resources, scopes, policies, and permissions.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the settings
