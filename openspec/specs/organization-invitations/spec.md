# organization-invitations Specification

## Purpose
Read, resend, and delete organization invitations. No table or model for organizations exists yet.

## Requirements

### Requirement: List invitations
`GET /admin/realms/{realm}/organizations/{org-id}/invitations`

The system SHALL return invitations filtered by `email`, `firstName`, `lastName`, `search`, or `status`, paged by `first` and `max`.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the invitations

#### Scenario: Paging
- **WHEN** a caller passes `first=0&max=5`
- **THEN** the response is 200 with at most 5 entries

#### Scenario: Empty result
- **WHEN** nothing matches
- **THEN** the response is 200 with an empty list

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view organizations
- **THEN** the response is 403

### Requirement: Get an invitation
`GET /admin/realms/{realm}/organizations/{org-id}/invitations/{id}`

The system SHALL return the invitation with the given id.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the invitation

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view organizations
- **THEN** the response is 403

#### Scenario: Unknown target
- **WHEN** the invitation does not exist
- **THEN** the response is 404

### Requirement: Delete an invitation
`DELETE /admin/realms/{realm}/organizations/{org-id}/invitations/{id}`

The system SHALL delete the invitation so its link stops working.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage organizations
- **THEN** the response is 403

#### Scenario: Unknown target
- **WHEN** the invitation does not exist
- **THEN** the response is 404

### Requirement: Resend an invitation
`POST /admin/realms/{realm}/organizations/{org-id}/invitations/{id}/resend`

The system SHALL send the invitation email again.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and one email is sent

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage organizations
- **THEN** the response is 403

#### Scenario: Unknown target
- **WHEN** the invitation does not exist
- **THEN** the response is 404
