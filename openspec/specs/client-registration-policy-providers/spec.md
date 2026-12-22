# client-registration-policy-providers Specification

## Purpose
List client registration policy providers. Backed by `src/models/component.rs` provider data.

## Requirements

### Requirement: List client registration policy providers
`GET /admin/realms/{realm}/client-registration-policy/providers`

The system SHALL return the providers with their config properties filled in.

#### Scenario: Success
- **WHEN** a caller lists
- **THEN** the response is 200 with the providers
