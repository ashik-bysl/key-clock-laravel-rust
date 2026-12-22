# required-actions Specification

## Purpose
Register and order the realm's required actions (steps a user must do at login). Backed by `src/models/required_action_provider.rs`.

## Requirements

### Requirement: List required actions
`GET /admin/realms/{realm}/authentication/required-actions`

The system SHALL return the realm's registered required actions in priority order.

#### Scenario: Success
- **WHEN** a caller sends a valid request
- **THEN** the response is 200 with the actions

### Requirement: List unregistered required actions
`GET /admin/realms/{realm}/authentication/unregistered-required-actions`

The system SHALL return the providers that are not yet registered as required actions.

#### Scenario: Success
- **WHEN** a caller sends a valid request
- **THEN** the response is 200 with the providers

### Requirement: Register a required action
`POST /admin/realms/{realm}/authentication/register-required-action`

The system SHALL register the provider named in the body as a required action.

#### Scenario: Success
- **WHEN** a caller sends a valid request
- **THEN** the response is 204 and the action is registered

### Requirement: Get a required action
`GET /admin/realms/{realm}/authentication/required-actions/{alias}`

The system SHALL return the required action with the alias.

#### Scenario: Success
- **WHEN** a caller sends a valid request
- **THEN** the response is 200 with the action

### Requirement: Update a required action
`PUT /admin/realms/{realm}/authentication/required-actions/{alias}`

The system SHALL update the action's name, enabled flag, and default-action flag.

#### Scenario: Success
- **WHEN** a caller sends a valid request
- **THEN** the response is 204 and the changes are stored

### Requirement: Delete a required action
`DELETE /admin/realms/{realm}/authentication/required-actions/{alias}`

The system SHALL unregister the required action.

#### Scenario: Success
- **WHEN** a caller sends a valid request
- **THEN** the response is 204 and the action is gone

### Requirement: Raise required action priority
`POST /admin/realms/{realm}/authentication/required-actions/{alias}/raise-priority`

The system SHALL move the action one place earlier.

#### Scenario: Success
- **WHEN** a caller sends a valid request
- **THEN** the response is 204 and the action runs earlier

### Requirement: Lower required action priority
`POST /admin/realms/{realm}/authentication/required-actions/{alias}/lower-priority`

The system SHALL move the action one place later.

#### Scenario: Success
- **WHEN** a caller sends a valid request
- **THEN** the response is 204 and the action runs later
