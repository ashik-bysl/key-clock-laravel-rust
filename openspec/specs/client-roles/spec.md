# client-roles Specification

## Purpose
Manage roles of one client: CRUD by name, composites, holders, and permissions. Backed by `src/models/keycloak_role.rs` (rows with `client_role = true`) and `src/models/role_attribute.rs`.

## Requirements

### Requirement: List client roles
`GET /admin/realms/{realm}/clients/{client-uuid}/roles`

The system SHALL return the client roles, filtered by `search`, paged by `first` and `max`. With `briefRepresentation=false` it SHALL include attributes.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the roles

#### Scenario: Paging
- **WHEN** a caller passes `first=0&max=5`
- **THEN** the response is 200 with at most 5 entries

#### Scenario: Empty result
- **WHEN** no role matches
- **THEN** the response is 200 with an empty list

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view roles
- **THEN** the response is 403

### Requirement: Create a client role
`POST /admin/realms/{realm}/clients/{client-uuid}/roles`

The system SHALL create a client role. The name MUST be unique within its client.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 201 and the role exists

#### Scenario: Invalid request
- **WHEN** the representation is invalid
- **THEN** the response is 400

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage roles
- **THEN** the response is 403

#### Scenario: Unknown target
- **WHEN** the client does not exist
- **THEN** the response is 404

#### Scenario: Duplicate role
- **WHEN** a role with the name already exists
- **THEN** the response is 409

#### Scenario: Server failure
- **WHEN** the role cannot be stored
- **THEN** the response is 500

### Requirement: Get a client role by name
`GET /admin/realms/{realm}/clients/{client-uuid}/roles/{role-name}`

The system SHALL return the role with the given name.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the role

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view roles
- **THEN** the response is 403

#### Scenario: Unknown target
- **WHEN** the role, client, or related item does not exist
- **THEN** the response is 404

### Requirement: Update a client role by name
`PUT /admin/realms/{realm}/clients/{client-uuid}/roles/{role-name}`

The system SHALL update the role's description and attributes.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the changes are stored

#### Scenario: Invalid request
- **WHEN** the representation or change is invalid
- **THEN** the response is 400

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage roles
- **THEN** the response is 403

#### Scenario: Unknown target
- **WHEN** the role, client, or related item does not exist
- **THEN** the response is 404

#### Scenario: Duplicate role
- **WHEN** a role with the name already exists
- **THEN** the response is 409

#### Scenario: Rename
- **WHEN** the body carries a different `name`
- **THEN** the response is 204 and the role has the new name, or 409 when it is taken

#### Scenario: Protected role
- **WHEN** the role is the `admin` role of the master realm and the body renames it
- **THEN** the response is 400

### Requirement: Delete a client role by name
`DELETE /admin/realms/{realm}/clients/{client-uuid}/roles/{role-name}`

The system SHALL delete the role and remove it from users, groups, and composites.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the role is gone

#### Scenario: Invalid request
- **WHEN** the role cannot be deleted
- **THEN** the response is 400

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage roles
- **THEN** the response is 403

#### Scenario: Unknown target
- **WHEN** the role, client, or related item does not exist
- **THEN** the response is 404

#### Scenario: Protected role
- **WHEN** the role is the `admin` role of the master realm, or the realm's default role
- **THEN** the response is 400 and the role stays

### Requirement: List composites of a client role
`GET /admin/realms/{realm}/clients/{client-uuid}/roles/{role-name}/composites`

The system SHALL return the roles that make up the composite role.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the child roles

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view roles
- **THEN** the response is 403

#### Scenario: Unknown target
- **WHEN** the role, client, or related item does not exist
- **THEN** the response is 404

### Requirement: Add composites to a client role
`POST /admin/realms/{realm}/clients/{client-uuid}/roles/{role-name}/composites`

The system SHALL make the role composite by adding the listed roles as children.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the children are added

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage roles
- **THEN** the response is 403

#### Scenario: Unknown target
- **WHEN** the role, client, or related item does not exist
- **THEN** the response is 404

#### Scenario: Cycle
- **WHEN** a listed role is the role itself, or already has the role among its composites
- **THEN** the response is 400 and nothing is added

#### Scenario: Invalid request
- **WHEN** the body is not an array of roles with ids, or lists more than 1000
- **THEN** the response is 400

### Requirement: Remove composites from a client role
`DELETE /admin/realms/{realm}/clients/{client-uuid}/roles/{role-name}/composites`

The system SHALL remove the listed roles from the role's children.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the children are removed

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage roles
- **THEN** the response is 403

#### Scenario: Unknown target
- **WHEN** the role, client, or related item does not exist
- **THEN** the response is 404

#### Scenario: Invalid request
- **WHEN** the body is not an array of roles with ids, or lists more than 1000
- **THEN** the response is 400

### Requirement: List client-level composites of a client role
`GET /admin/realms/{realm}/clients/{client-uuid}/roles/{role-name}/composites/clients/{targetClientUuid}`

The system SHALL return the children that are roles of the given client.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with those roles

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view roles
- **THEN** the response is 403

#### Scenario: Unknown target
- **WHEN** the role, client, or related item does not exist
- **THEN** the response is 404

### Requirement: List realm-level composites of a client role
`GET /admin/realms/{realm}/clients/{client-uuid}/roles/{role-name}/composites/realm`

The system SHALL return the children that are realm roles.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with those roles

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view roles
- **THEN** the response is 403

#### Scenario: Unknown target
- **WHEN** the role, client, or related item does not exist
- **THEN** the response is 404

### Requirement: List groups with a client role
`GET /admin/realms/{realm}/clients/{client-uuid}/roles/{role-name}/groups`

The system SHALL return the groups that have the role, paged by `first` and `max`. With `briefRepresentation=true` it SHALL return a reduced form.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the groups

#### Scenario: Paging
- **WHEN** a caller passes `first=0&max=5`
- **THEN** the response is 200 with at most 5 entries

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view roles
- **THEN** the response is 403

#### Scenario: Unknown target
- **WHEN** the role does not exist
- **THEN** the response is 404

### Requirement: List users with a client role
`GET /admin/realms/{realm}/clients/{client-uuid}/roles/{role-name}/users`

The system SHALL return the users that have the role, paged by `first` and `max`. With `briefRepresentation=true` it SHALL return a reduced form.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the users

#### Scenario: Paging
- **WHEN** a caller passes `first=0&max=5`
- **THEN** the response is 200 with at most 5 entries

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view roles
- **THEN** the response is 403

#### Scenario: Unknown target
- **WHEN** the role does not exist
- **THEN** the response is 404

### Requirement: Get client role management permissions
`GET /admin/realms/{realm}/clients/{client-uuid}/roles/{role-name}/management/permissions`

The system SHALL return whether fine-grained permissions are enabled for the role, with their references.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with a management permission reference

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view roles
- **THEN** the response is 403

#### Scenario: Unknown target
- **WHEN** the role, client, or related item does not exist
- **THEN** the response is 404

### Requirement: Set client role management permissions
`PUT /admin/realms/{realm}/clients/{client-uuid}/roles/{role-name}/management/permissions`

The system SHALL enable or disable fine-grained permissions for the role and return the resulting reference.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the updated reference

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage roles
- **THEN** the response is 403

#### Scenario: Unknown target
- **WHEN** the role, client, or related item does not exist
- **THEN** the response is 404
