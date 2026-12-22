# groups Specification

## Purpose
Create, find, read, change, and delete groups of a realm, count them, and control fine-grained permissions. Backed by `src/models/keycloak_group.rs` and `src/models/group_attribute.rs`.

## Requirements

### Requirement: List groups
`GET /admin/realms/{realm}/groups`

The system SHALL return the group hierarchy (name and id), filtered by `search`, `q`, or `exact`, paged by `first` and `max`. `populateHierarchy`, `briefRepresentation`, and `subGroupsCount` SHALL control the detail returned.

#### Scenario: Success
- **WHEN** a caller lists with `search=ops`
- **THEN** the response is 200 with matching groups

#### Scenario: Paging
- **WHEN** a caller passes `first=0&max=5`
- **THEN** the response is 200 with at most 5 groups

#### Scenario: Empty result
- **WHEN** no group matches
- **THEN** the response is 200 with an empty list

#### Scenario: Unparsable filter
- **WHEN** a `q` pair is not `key:value`, `q` has more than 20 pairs, or a filter holds a NUL
- **THEN** the response is 400

#### Scenario: Filters search every depth
- **WHEN** `search` or `q` is given (`exact` makes `search` an equality match)
- **THEN** the response is a flat list of matching groups of any depth, each with its `path`

### Requirement: Create a top-level group
`POST /admin/realms/{realm}/groups`

The system SHALL create a top-level group from the representation.

#### Scenario: Group created
- **WHEN** a caller posts a new valid group
- **THEN** the response is 201 and the group exists

#### Scenario: Existing group set
- **WHEN** the body names an existing group id
- **THEN** the response is 204

#### Scenario: Invalid body
- **WHEN** the representation is invalid
- **THEN** the response is 400

#### Scenario: Duplicate name
- **WHEN** a sibling group already has the name
- **THEN** the response is 409 and nothing changes

#### Scenario: Too deep
- **WHEN** a new group or a move would nest groups more than 100 levels
- **THEN** the response is 400

#### Scenario: Unknown group
- **WHEN** the body names an `id` that is not a group of the realm
- **THEN** the response is 404

### Requirement: Count groups
`GET /admin/realms/{realm}/groups/count`

The system SHALL return the number of groups, filtered by `search`. With `top=true` it SHALL count top-level groups only.

#### Scenario: Success
- **WHEN** a caller counts with `top=true`
- **THEN** the response is 200 with the count of top-level groups

### Requirement: Get a group
`GET /admin/realms/{realm}/groups/{group-id}`

The system SHALL return the group.

#### Scenario: Success
- **WHEN** a caller gets an existing group
- **THEN** the response is 200 with the group

#### Scenario: Group of another realm
- **WHEN** the group belongs to a different realm
- **THEN** the response is 404 with `Group not found.`

### Requirement: Update a group
`PUT /admin/realms/{realm}/groups/{group-id}`

The system SHALL update the group's name and attributes. Subgroups in the body SHALL be ignored.

#### Scenario: Success
- **WHEN** a caller puts a valid representation
- **THEN** the response is 204 and the changes are stored

#### Scenario: Invalid body
- **WHEN** the representation is invalid
- **THEN** the response is 400

#### Scenario: Duplicate name
- **WHEN** a sibling group already has the name
- **THEN** the response is 409 and nothing changes

### Requirement: Delete a group
`DELETE /admin/realms/{realm}/groups/{group-id}`

The system SHALL delete the group and its subgroups.

#### Scenario: Success
- **WHEN** a caller deletes an existing group
- **THEN** the response is 204 and the group and its subgroups are gone

### Requirement: Get group management permissions
`GET /admin/realms/{realm}/groups/{group-id}/management/permissions`

The system SHALL return whether fine-grained permissions are enabled for the group, with their references.

#### Scenario: Success
- **WHEN** a caller gets the reference
- **THEN** the response is 200 with a management permission reference

### Requirement: Set group management permissions
`PUT /admin/realms/{realm}/groups/{group-id}/management/permissions`

The system SHALL enable or disable fine-grained permissions for the group and return the resulting reference.

#### Scenario: Success
- **WHEN** a caller puts a reference with `enabled=true`
- **THEN** the response is 200 with the updated reference
