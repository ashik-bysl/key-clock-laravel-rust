# resource-server Specification

## Purpose
Read and change a client's authorization services settings and import a full configuration. Backed by `src/models/resource_server.rs`. The client MUST have authorization enabled.

## Requirements

### Requirement: Get resource server
`GET /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server`

The system SHALL return the client's resource server configuration.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the resource server

### Requirement: Update resource server
`PUT /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server`

The system SHALL update the resource server's policy enforcement mode and decision strategy.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the settings are stored

### Requirement: Import resource server config
`POST /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/import`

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
