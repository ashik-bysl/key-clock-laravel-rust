# organization-members Specification

## Purpose
Manage members of an organization and invite users to it. Backed by `src/models/user_entity.rs`. No table or model for organizations exists yet.

## Requirements

### Requirement: List organization members
`GET /admin/realms/{realm}/organizations/{org-id}/members`

The system SHALL return members filtered by `search`, `exact`, or `membershipType`, paged by `first` and `max`. With `briefRepresentation=true` it SHALL return a reduced form.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the members

#### Scenario: Paging
- **WHEN** a caller passes `first=0&max=5`
- **THEN** the response is 200 with at most 5 entries

#### Scenario: Empty result
- **WHEN** nothing matches
- **THEN** the response is 200 with an empty list

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view organizations
- **THEN** the response is 403

### Requirement: Add a member
`POST /admin/realms/{realm}/organizations/{org-id}/members`

The system SHALL add the user with the given id as a member.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 201 and the user is a member

#### Scenario: Invalid request
- **WHEN** the user id is missing or unknown
- **THEN** the response is 400

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage organizations
- **THEN** the response is 403

#### Scenario: Conflict
- **WHEN** the user is already a member
- **THEN** the response is 409

### Requirement: Count members
`GET /admin/realms/{realm}/organizations/{org-id}/members/count`

The system SHALL return the number of members.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the count

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view organizations
- **THEN** the response is 403

### Requirement: Invite an existing user
`POST /admin/realms/{realm}/organizations/{org-id}/members/invite-existing-user`

The system SHALL email an existing user an invitation to join. `client_id` SHALL pick the client for the link.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and one email is sent

#### Scenario: Invalid request
- **WHEN** the user is unknown or the request is invalid
- **THEN** the response is 400

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage organizations
- **THEN** the response is 403

#### Scenario: Server failure
- **WHEN** the email cannot be sent
- **THEN** the response is 500

### Requirement: Invite a user by email
`POST /admin/realms/{realm}/organizations/{org-id}/members/invite-user`

The system SHALL invite an existing user or send a registration link to a new email address. `client_id` SHALL pick the client for the link.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and one email is sent

#### Scenario: Invalid request
- **WHEN** the email is invalid
- **THEN** the response is 400

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage organizations
- **THEN** the response is 403

#### Scenario: Conflict
- **WHEN** the user is already a member
- **THEN** the response is 409

#### Scenario: Server failure
- **WHEN** the email cannot be sent
- **THEN** the response is 500

### Requirement: Get a member
`GET /admin/realms/{realm}/organizations/{org-id}/members/{member-id}`

The system SHALL return the member with the given id.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the member

#### Scenario: Invalid request
- **WHEN** the user is not a member of the organization
- **THEN** the response is 400

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view organizations
- **THEN** the response is 403

### Requirement: Remove a member
`DELETE /admin/realms/{realm}/organizations/{org-id}/members/{member-id}`

The system SHALL remove the user from the organization.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the user is no longer a member

#### Scenario: Invalid request
- **WHEN** the user is not a member of the organization
- **THEN** the response is 400

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage organizations
- **THEN** the response is 403

### Requirement: List organization groups of a member
`GET /admin/realms/{realm}/organizations/{org-id}/members/{member-id}/groups`

The system SHALL return the organization groups the member belongs to, filtered by `search`, paged by `first` and `max`. With `briefRepresentation=true` it SHALL return a reduced form.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the groups

#### Scenario: Invalid request
- **WHEN** the user is not a member of the organization
- **THEN** the response is 400

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view organizations
- **THEN** the response is 403

### Requirement: Change a member's membership type
`PUT /admin/realms/{realm}/organizations/{org-id}/members/{member-id}/membership-type`

The system SHALL set the member's membership type from the body.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the type is stored

#### Scenario: Invalid request
- **WHEN** the membership type is invalid
- **THEN** the response is 400

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage organizations
- **THEN** the response is 403

#### Scenario: Unknown target
- **WHEN** the member does not exist
- **THEN** the response is 404

### Requirement: List organizations of a member
`GET /admin/realms/{realm}/organizations/{org-id}/members/{member-id}/organizations`

The system SHALL return the organizations the member belongs to. With `briefRepresentation=true` it SHALL return a reduced form.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the organizations

#### Scenario: Invalid request
- **WHEN** the user id is invalid
- **THEN** the response is 400

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view organizations
- **THEN** the response is 403
