# group-subgroups-and-members Specification

## Purpose
Read and add subgroups of a group, and list its members. Backed by `src/models/keycloak_group.rs` (column `parent_group`) and `src/models/user_entity.rs`.

## Requirements

### Requirement: List subgroups
`GET /admin/realms/{realm}/groups/{group-id}/children`

The system SHALL return the direct subgroups of the group, filtered by `search` or `exact`, paged by `first` and `max`. `subGroupsCount` and `briefRepresentation` SHALL control detail.

#### Scenario: Success
- **WHEN** a caller lists
- **THEN** the response is 200 with the direct children only

#### Scenario: Paging
- **WHEN** a caller passes `first=0&max=5`
- **THEN** the response is 200 with at most 5 subgroups

#### Scenario: No children
- **WHEN** the group has no subgroups
- **THEN** the response is 200 with an empty list

### Requirement: Add a subgroup
`POST /admin/realms/{realm}/groups/{group-id}/children`

The system SHALL create a subgroup under the group, or move an existing group there when the body names its id.

#### Scenario: Subgroup created
- **WHEN** a caller posts a new valid group
- **THEN** the response is 201 and the group is a child

#### Scenario: Existing group moved
- **WHEN** the body names an existing group id
- **THEN** the response is 204 and the group's parent changes

#### Scenario: Invalid body
- **WHEN** the representation is invalid
- **THEN** the response is 400

#### Scenario: Duplicate name
- **WHEN** a child with the name already exists
- **THEN** the response is 409

#### Scenario: Move into own subtree
- **WHEN** the body names the group itself or one of its ancestors
- **THEN** the response is 400 and nothing changes

#### Scenario: Group of another realm
- **WHEN** the parent or the group named by `id` belongs to a different realm
- **THEN** the response is 404

### Requirement: List group members
`GET /admin/realms/{realm}/groups/{group-id}/members`

The system SHALL return the users in the group, paged by `first` and `max`. With `briefRepresentation=true` it SHALL return a reduced form.

#### Scenario: Success
- **WHEN** a caller lists
- **THEN** the response is 200 with the members

#### Scenario: Paging
- **WHEN** a caller passes `first=0&max=5`
- **THEN** the response is 200 with at most 5 members

#### Scenario: No members
- **WHEN** the group is empty
- **THEN** the response is 200 with an empty list
