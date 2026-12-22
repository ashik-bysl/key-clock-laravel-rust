# authenticator-configs Specification

## Purpose
Manage authenticator configurations and read provider config descriptions. Backed by `src/models/authenticator_config.rs`.

## Requirements

### Requirement: Create an authenticator config
`POST /admin/realms/{realm}/authentication/config`

The system SHALL create an authenticator configuration from the representation.

#### Scenario: Success
- **WHEN** a caller sends a valid request
- **THEN** the response is 201 and the config exists

#### Scenario: Conflict
- **WHEN** the alias is already used
- **THEN** the response is 409

### Requirement: Get an authenticator config
`GET /admin/realms/{realm}/authentication/config/{id}`

The system SHALL return the configuration with the given id.

#### Scenario: Success
- **WHEN** a caller sends a valid request
- **THEN** the response is 200 with the config

### Requirement: Update an authenticator config
`PUT /admin/realms/{realm}/authentication/config/{id}`

The system SHALL update the configuration.

#### Scenario: Success
- **WHEN** a caller sends a valid request
- **THEN** the response is 204 and the changes are stored

### Requirement: Delete an authenticator config
`DELETE /admin/realms/{realm}/authentication/config/{id}`

The system SHALL delete the configuration.

#### Scenario: Success
- **WHEN** a caller sends a valid request
- **THEN** the response is 204 and the config is gone

### Requirement: Get authenticator config description
`GET /admin/realms/{realm}/authentication/config-description/{providerId}`

The system SHALL describe the config properties of the authenticator provider.

#### Scenario: Success
- **WHEN** a caller sends a valid request
- **THEN** the response is 200 with the description
