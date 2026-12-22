# organization-identity-providers Specification

## Purpose
Link realm identity providers to an organization. Backed by `src/models/identity_provider.rs`. No table or model for organizations exists yet.

## Requirements

### Requirement: List organization identity providers
`GET /admin/realms/{realm}/organizations/{org-id}/identity-providers`

The system SHALL return the identity providers linked to the organization.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the providers

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view organizations
- **THEN** the response is 403

### Requirement: Link an identity provider
`POST /admin/realms/{realm}/organizations/{org-id}/identity-providers`

The system SHALL link the provider named by the body to the organization.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the provider is linked

#### Scenario: Invalid request
- **WHEN** the provider is unknown
- **THEN** the response is 400

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage organizations
- **THEN** the response is 403

#### Scenario: Conflict
- **WHEN** the provider is already linked to an organization
- **THEN** the response is 409

### Requirement: Get a linked identity provider
`GET /admin/realms/{realm}/organizations/{org-id}/identity-providers/{alias}`

The system SHALL return the provider linked under the alias.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the provider

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view organizations
- **THEN** the response is 403

#### Scenario: Unknown target
- **WHEN** the provider is not linked to the organization
- **THEN** the response is 404

### Requirement: Update a linked identity provider
`PUT /admin/realms/{realm}/organizations/{org-id}/identity-providers/{alias}`

The system SHALL update the per-link config of the provider.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the config is stored

#### Scenario: Invalid request
- **WHEN** the request is invalid
- **THEN** the response is 400

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage organizations
- **THEN** the response is 403

#### Scenario: Unknown target
- **WHEN** the provider is not linked to the organization
- **THEN** the response is 404

### Requirement: Unlink an identity provider
`DELETE /admin/realms/{realm}/organizations/{org-id}/identity-providers/{alias}`

The system SHALL remove the link between the provider and the organization.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the link is gone

#### Scenario: Invalid request
- **WHEN** the request is invalid
- **THEN** the response is 400

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage organizations
- **THEN** the response is 403

#### Scenario: Unknown target
- **WHEN** the provider is not linked to the organization
- **THEN** the response is 404

### Requirement: List organization groups for a provider
`GET /admin/realms/{realm}/organizations/{org-id}/identity-providers/{alias}/groups`

The system SHALL return the organization groups tied to the linked provider, filtered by `search`, `exact`, or `q`, paged by `first` and `max`.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the groups

#### Scenario: Paging
- **WHEN** a caller passes `first=0&max=5`
- **THEN** the response is 200 with at most 5 entries

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view organizations
- **THEN** the response is 403

#### Scenario: Unknown target
- **WHEN** the provider is not linked to the organization
- **THEN** the response is 404
