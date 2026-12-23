# roles-by-id Specification

## Purpose
Read and change any role, realm or client, by its id. Backed by `src/models/keycloak_role.rs`.

## Requirements

### Requirement: Get a role by id
`GET /admin/realms/{realm}/roles-by-id/{role-id}`

The system SHALL return the role with the given id, whether it is a realm or client role.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the role

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view roles
- **THEN** the response is 403

#### Scenario: Unknown target
- **WHEN** the role does not exist in the realm
- **THEN** the response is 404

### Requirement: Update a role by id
`PUT /admin/realms/{realm}/roles-by-id/{role-id}`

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
- **WHEN** the role does not exist in the realm
- **THEN** the response is 404

#### Scenario: Rename
- **WHEN** the body carries a different `name`
- **THEN** the response is 204 and the role has the new name, or 409 when it is taken

#### Scenario: Protected role
- **WHEN** the role is the `admin` role of the master realm and the body renames it
- **THEN** the response is 400

### Requirement: Delete a role by id
`DELETE /admin/realms/{realm}/roles-by-id/{role-id}`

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
- **WHEN** the role does not exist in the realm
- **THEN** the response is 404

#### Scenario: Protected role
- **WHEN** the role is the `admin` role of the master realm, or the realm's default role
- **THEN** the response is 400 and the role stays

### Requirement: List composites of a role by id
`GET /admin/realms/{realm}/roles-by-id/{role-id}/composites`

The system SHALL return the role's children, filtered by `search`, paged by `first` and `max`.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the child roles

#### Scenario: Paging
- **WHEN** a caller passes `first=0&max=5`
- **THEN** the response is 200 with at most 5 entries

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view roles
- **THEN** the response is 403

#### Scenario: Unknown target
- **WHEN** the role does not exist in the realm
- **THEN** the response is 404

### Requirement: Add composites to a role by id
`POST /admin/realms/{realm}/roles-by-id/{role-id}/composites`

The system SHALL make the role composite by adding the listed roles as children.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the children are added

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage roles
- **THEN** the response is 403

#### Scenario: Unknown target
- **WHEN** the role does not exist in the realm
- **THEN** the response is 404

#### Scenario: Cycle
- **WHEN** a listed role is the role itself, or already has the role among its composites
- **THEN** the response is 400 and nothing is added

#### Scenario: Invalid request
- **WHEN** the body is not an array of roles with ids, or lists more than 1000
- **THEN** the response is 400

### Requirement: Remove composites from a role by id
`DELETE /admin/realms/{realm}/roles-by-id/{role-id}/composites`

The system SHALL remove the listed roles from the role's children.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the children are removed

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage roles
- **THEN** the response is 403

#### Scenario: Unknown target
- **WHEN** the role does not exist in the realm
- **THEN** the response is 404

#### Scenario: Invalid request
- **WHEN** the body is not an array of roles with ids, or lists more than 1000
- **THEN** the response is 400

### Requirement: List client-level composites by role id
`GET /admin/realms/{realm}/roles-by-id/{role-id}/composites/clients/{clientUuid}`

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

### Requirement: List realm-level composites by role id
`GET /admin/realms/{realm}/roles-by-id/{role-id}/composites/realm`

The system SHALL return the children that are realm roles.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with those roles

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view roles
- **THEN** the response is 403

#### Scenario: Unknown target
- **WHEN** the role does not exist in the realm
- **THEN** the response is 404

### Requirement: Get role management permissions by id
`GET /admin/realms/{realm}/roles-by-id/{role-id}/management/permissions`

The system SHALL return whether fine-grained permissions are enabled for the role, with their references.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with a management permission reference

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view roles
- **THEN** the response is 403

### Requirement: Set role management permissions by id
`PUT /admin/realms/{realm}/roles-by-id/{role-id}/management/permissions`

The system SHALL enable or disable fine-grained permissions for the role and return the resulting reference.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the updated reference

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage roles
- **THEN** the response is 403
