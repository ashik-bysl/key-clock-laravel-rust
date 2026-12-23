# group-role-mappings Specification

## Purpose
Map realm roles to groups. Backed by `src/models/keycloak_group.rs` and `src/models/keycloak_role.rs`. Client-level role mappings are in a separate tag.

## Requirements

### Requirement: List role mappings of a group
`GET /admin/realms/{realm}/groups/{group-id}/role-mappings`

The system SHALL return realm-level and client-level role mappings of a group.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with both levels

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view roles
- **THEN** the response is 403

### Requirement: Add realm roles to a group
`POST /admin/realms/{realm}/groups/{group-id}/role-mappings/realm`

The system SHALL map the listed realm roles to a group.

Each entry SHALL carry the `id` and `name` of a role at that level. If any role is missing, belongs to another realm or level, or has a different name, the system SHALL reject the whole request and change nothing. Mapping a role twice SHALL change nothing.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the roles are mapped

#### Scenario: Invalid request
- **WHEN** the body is not an array of at most 1000 entries that each have a string `id` and a string `name`
- **THEN** the response is 400

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage roles
- **THEN** the response is 403

#### Scenario: Unknown target
- **WHEN** the owner, the client, or any listed role does not exist at that level, or its name does not match its id
- **THEN** the response is 404 and nothing is changed

#### Scenario: Server failure
- **WHEN** the mapping cannot be stored
- **THEN** the response is 500

### Requirement: Remove realm roles from a group
`DELETE /admin/realms/{realm}/groups/{group-id}/role-mappings/realm`

The system SHALL remove the listed realm roles from a group.

Roles that are not mapped SHALL be ignored, and one unknown role SHALL reject the whole request. A request with no body SHALL remove every direct mapping of that level; an empty list SHALL remove none.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the roles are no longer mapped

#### Scenario: Invalid request
- **WHEN** the body is not an array of at most 1000 entries that each have a string `id` and a string `name`
- **THEN** the response is 400

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage roles
- **THEN** the response is 403

#### Scenario: Unknown target
- **WHEN** the owner, the client, or any listed role does not exist at that level, or its name does not match its id
- **THEN** the response is 404 and nothing is changed

#### Scenario: Server failure
- **WHEN** the mapping cannot be stored
- **THEN** the response is 500

#### Scenario: No body
- **WHEN** the request has no body
- **THEN** the response is 204 and every direct mapping of that level is removed

### Requirement: List realm roles of a group
`GET /admin/realms/{realm}/groups/{group-id}/role-mappings/realm`

The system SHALL return the realm roles mapped directly to a group.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the roles

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view roles
- **THEN** the response is 403

### Requirement: List assignable realm roles for a group
`GET /admin/realms/{realm}/groups/{group-id}/role-mappings/realm/available`

The system SHALL return the realm roles that can still be mapped to a group.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 and excludes roles the owner already has, whether mapped directly, through a composite, or through a group

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view roles
- **THEN** the response is 403

### Requirement: List effective realm roles of a group
`GET /admin/realms/{realm}/groups/{group-id}/role-mappings/realm/composite`

The system SHALL return the realm roles effective for a group, resolving composite roles recursively and including roles of the group's ancestor groups.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 including roles reached through composites and groups

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view roles
- **THEN** the response is 403
