# organization-groups Specification

## Purpose
Manage groups inside an organization and their members. Backed by `src/models/keycloak_group.rs`. No table or model for organizations exists yet.

## Requirements

### Requirement: List organization groups
`GET /admin/realms/{realm}/organizations/{org-id}/groups`

The system SHALL return the organization's group hierarchy, filtered by `search`, `exact`, or `q`, paged by `first` and `max`. With `briefRepresentation=true` it SHALL return a reduced form. `populateHierarchy` and `subGroupsCount` SHALL control hierarchy and counts.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the groups

#### Scenario: Paging
- **WHEN** a caller passes `first=0&max=5`
- **THEN** the response is 200 with at most 5 entries

#### Scenario: Empty result
- **WHEN** nothing matches
- **THEN** the response is 200 with an empty list

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view organizations
- **THEN** the response is 403

### Requirement: Create or move a top-level organization group
`POST /admin/realms/{realm}/organizations/{org-id}/groups`

The system SHALL create a top-level group, or move an existing group to the top level when the body names its id.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 201 for a new group

#### Scenario: Existing group moved
- **WHEN** the body names an existing group
- **THEN** the response is 204

#### Scenario: Invalid request
- **WHEN** the representation is invalid
- **THEN** the response is 400

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage organizations
- **THEN** the response is 403

#### Scenario: Unknown target
- **WHEN** the group to move does not exist
- **THEN** the response is 404

#### Scenario: Conflict
- **WHEN** a top-level group with the name exists
- **THEN** the response is 409

### Requirement: Get an organization group by path
`GET /admin/realms/{realm}/organizations/{org-id}/groups/group-by-path/{path}`

The system SHALL return the group at the path. The path MAY contain slashes. With `briefRepresentation=true` it SHALL return a reduced form. `subGroupsCount` SHALL control the subgroup count field.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the group

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view organizations
- **THEN** the response is 403

#### Scenario: Unknown target
- **WHEN** no group exists at the path
- **THEN** the response is 404

### Requirement: Get an organization group
`GET /admin/realms/{realm}/organizations/{org-id}/groups/{group-id}`

The system SHALL return the group. `subGroupsCount` SHALL control the subgroup count field.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the group

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view organizations
- **THEN** the response is 403

### Requirement: Update an organization group
`PUT /admin/realms/{realm}/organizations/{org-id}/groups/{group-id}`

The system SHALL update the group's name and attributes.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the changes are stored

#### Scenario: Invalid request
- **WHEN** the request is invalid
- **THEN** the response is 400

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage organizations
- **THEN** the response is 403

#### Scenario: Conflict
- **WHEN** a sibling group has the name
- **THEN** the response is 409

### Requirement: Delete an organization group
`DELETE /admin/realms/{realm}/organizations/{org-id}/groups/{group-id}`

The system SHALL delete the group and its subgroups.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the group is gone

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage organizations
- **THEN** the response is 403

#### Scenario: Unknown target
- **WHEN** the group does not exist
- **THEN** the response is 404

### Requirement: List organization subgroups
`GET /admin/realms/{realm}/organizations/{org-id}/groups/{group-id}/children`

The system SHALL return the group's direct subgroups, filtered by `search` or `exact`, paged by `first` and `max`. `subGroupsCount` SHALL control the subgroup count field.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the subgroups

#### Scenario: Paging
- **WHEN** a caller passes `first=0&max=5`
- **THEN** the response is 200 with at most 5 entries

#### Scenario: Empty result
- **WHEN** nothing matches
- **THEN** the response is 200 with an empty list

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view organizations
- **THEN** the response is 403

### Requirement: Create or move an organization subgroup
`POST /admin/realms/{realm}/organizations/{org-id}/groups/{group-id}/children`

The system SHALL create a subgroup, or move an existing group under this group when the body names its id.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 201 for a new subgroup

#### Scenario: Existing group moved
- **WHEN** the body names an existing group
- **THEN** the response is 204

#### Scenario: Invalid request
- **WHEN** the representation is invalid
- **THEN** the response is 400

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage organizations
- **THEN** the response is 403

#### Scenario: Unknown target
- **WHEN** the parent or moved group does not exist
- **THEN** the response is 404

#### Scenario: Conflict
- **WHEN** a child with the name exists
- **THEN** the response is 409

### Requirement: List organization group members
`GET /admin/realms/{realm}/organizations/{org-id}/groups/{group-id}/members`

The system SHALL return the users in the group, paged by `first` and `max`. With `briefRepresentation=true` it SHALL return a reduced form.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the members

#### Scenario: Paging
- **WHEN** a caller passes `first=0&max=5`
- **THEN** the response is 200 with at most 5 entries

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view organizations
- **THEN** the response is 403

### Requirement: Add a user to an organization group
`PUT /admin/realms/{realm}/organizations/{org-id}/groups/{group-id}/members/{userId}`

The system SHALL add the user to the group. The user MUST be a member of the organization.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the user is in the group

#### Scenario: Invalid request
- **WHEN** the user is not a member of the organization
- **THEN** the response is 400

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage organizations
- **THEN** the response is 403

#### Scenario: Unknown target
- **WHEN** the group or user does not exist
- **THEN** the response is 404

#### Scenario: Conflict
- **WHEN** the user is already in the group
- **THEN** the response is 409

### Requirement: Remove a user from an organization group
`DELETE /admin/realms/{realm}/organizations/{org-id}/groups/{group-id}/members/{userId}`

The system SHALL remove the user from the group.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204

#### Scenario: Invalid request
- **WHEN** the user is not in the group
- **THEN** the response is 400

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage organizations
- **THEN** the response is 403

#### Scenario: Unknown target
- **WHEN** the group or user does not exist
- **THEN** the response is 404
