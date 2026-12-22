# user-profile Specification

## Purpose
Read and change the realm's user profile configuration. Reads `src/models/component.rs` configuration for the profile.

## Requirements

### Requirement: Get user profile configuration
`GET /admin/realms/{realm}/users/profile`

The system SHALL return the realm's user profile configuration.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the configuration

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view the realm
- **THEN** the response is 403

### Requirement: Update user profile configuration
`PUT /admin/realms/{realm}/users/profile`

The system SHALL replace the realm's user profile configuration.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the stored configuration

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage the realm
- **THEN** the response is 403

### Requirement: Get user profile metadata
`GET /admin/realms/{realm}/users/profile/metadata`

The system SHALL return the metadata of the user profile, such as attributes and groups.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the metadata

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view the realm
- **THEN** the response is 403
