# authentication-providers Specification

## Purpose
List the provider types available for authentication flows.

## Requirements

### Requirement: List authenticator providers
`GET /admin/realms/{realm}/authentication/authenticator-providers`

The system SHALL return the authenticator providers available to flows.

#### Scenario: Success
- **WHEN** a caller sends a valid request
- **THEN** the response is 200 with the providers

### Requirement: List client authenticator providers
`GET /admin/realms/{realm}/authentication/client-authenticator-providers`

The system SHALL return the providers that can authenticate clients.

#### Scenario: Success
- **WHEN** a caller sends a valid request
- **THEN** the response is 200 with the providers

### Requirement: List form action providers
`GET /admin/realms/{realm}/authentication/form-action-providers`

The system SHALL return the form action providers.

#### Scenario: Success
- **WHEN** a caller sends a valid request
- **THEN** the response is 200 with the providers

### Requirement: List form providers
`GET /admin/realms/{realm}/authentication/form-providers`

The system SHALL return the form providers.

#### Scenario: Success
- **WHEN** a caller sends a valid request
- **THEN** the response is 200 with the providers

### Requirement: List per-client config descriptions
`GET /admin/realms/{realm}/authentication/per-client-config-description`

The system SHALL return config descriptions for client authenticators.

#### Scenario: Success
- **WHEN** a caller sends a valid request
- **THEN** the response is 200 with the descriptions
