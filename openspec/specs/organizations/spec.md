# organizations Specification

## Purpose
Create, find, read, change, and delete organizations of a realm. No table or model for organizations exists yet.

## Requirements

### Requirement: List organizations
`GET /admin/realms/{realm}/organizations`

The system SHALL return organizations filtered by `search`, `exact`, `q` (attribute query), or `identityProvider`, paged by `first` and `max`. With `briefRepresentation=true` it SHALL return a reduced form.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the matching organizations

#### Scenario: Paging
- **WHEN** a caller passes `first=0&max=5`
- **THEN** the response is 200 with at most 5 entries

#### Scenario: Empty result
- **WHEN** nothing matches
- **THEN** the response is 200 with an empty list

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view organizations
- **THEN** the response is 403

#### Scenario: Unknown target
- **WHEN** the filtering identity provider does not exist
- **THEN** the response is 404

### Requirement: Create an organization
`POST /admin/realms/{realm}/organizations`

The system SHALL create an organization. Its name and alias MUST be unique in the realm.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 201 and the organization exists

#### Scenario: Invalid request
- **WHEN** the representation is invalid or the name or alias is taken
- **THEN** the response is 400

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage organizations
- **THEN** the response is 403

### Requirement: Count organizations
`GET /admin/realms/{realm}/organizations/count`

The system SHALL return the number of organizations matching the same filters as the list. Filters are `search`, `exact`, `q`, and `identityProvider`.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the count

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view organizations
- **THEN** the response is 403

### Requirement: Get an organization
`GET /admin/realms/{realm}/organizations/{org-id}`

The system SHALL return the organization.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the organization

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view organizations
- **THEN** the response is 403

### Requirement: Update an organization
`PUT /admin/realms/{realm}/organizations/{org-id}`

The system SHALL update the organization from the representation.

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
- **WHEN** the new name or alias belongs to another organization
- **THEN** the response is 409

### Requirement: Delete an organization
`DELETE /admin/realms/{realm}/organizations/{org-id}`

The system SHALL delete the organization with its memberships, groups, and invitations.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the organization is gone

#### Scenario: Invalid request
- **WHEN** the request is invalid
- **THEN** the response is 400

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage organizations
- **THEN** the response is 403

### Requirement: List organizations of a user
`GET /admin/realms/{realm}/organizations/members/{member-id}/organizations`

The system SHALL return the organizations the user belongs to. With `briefRepresentation=false` it SHALL include attributes.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the organizations

#### Scenario: Invalid request
- **WHEN** the user id is invalid
- **THEN** the response is 400

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view organizations
- **THEN** the response is 403
