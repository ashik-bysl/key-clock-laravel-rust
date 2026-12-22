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

### Requirement: Add composites to a role by id
`POST /admin/realms/{realm}/roles-by-id/{role-id}/composites`

The system SHALL make the role composite by adding the listed roles as children.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the children are added

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage roles
- **THEN** the response is 403

### Requirement: Remove composites from a role by id
`DELETE /admin/realms/{realm}/roles-by-id/{role-id}/composites`

The system SHALL remove the listed roles from the role's children.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the children are removed

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage roles
- **THEN** the response is 403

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
