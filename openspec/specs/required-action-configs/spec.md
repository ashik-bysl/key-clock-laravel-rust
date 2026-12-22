# required-action-configs Specification

## Purpose
Read and change configuration of a required action. Backed by `src/models/required_action_provider.rs`.

## Requirements

### Requirement: Get required action config
`GET /admin/realms/{realm}/authentication/required-actions/{alias}/config`

The system SHALL return the action's configuration.

#### Scenario: Success
- **WHEN** a caller sends a valid request
- **THEN** the response is 200 with the config

### Requirement: Update required action config
`PUT /admin/realms/{realm}/authentication/required-actions/{alias}/config`

The system SHALL replace the action's configuration.

#### Scenario: Success
- **WHEN** a caller sends a valid request
- **THEN** the response is 204 and the config is stored

### Requirement: Delete required action config
`DELETE /admin/realms/{realm}/authentication/required-actions/{alias}/config`

The system SHALL delete the action's configuration.

#### Scenario: Success
- **WHEN** a caller sends a valid request
- **THEN** the response is 204 and the config is gone

### Requirement: Get required action config description
`GET /admin/realms/{realm}/authentication/required-actions/{alias}/config-description`

The system SHALL describe the config properties of the action's provider.

#### Scenario: Success
- **WHEN** a caller sends a valid request
- **THEN** the response is 200 with the description
