# realm-client-policies Specification

## Purpose
Read and change client policies, profiles, and types of a realm, convert client descriptions, and report client session stats and credential registrators. Backed by `src/models/client.rs`, `src/models/client_session.rs`, `src/models/component.rs`.

## Requirements

### Requirement: Get client policies
`GET /admin/realms/{realm}/client-policies/policies`

The system SHALL return the realm's client policies. With `include-global-policies=true` it SHALL include global policies.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the policies

### Requirement: Update client policies
`PUT /admin/realms/{realm}/client-policies/policies`

The system SHALL replace the realm's client policies.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200

### Requirement: Get client profiles
`GET /admin/realms/{realm}/client-policies/profiles`

The system SHALL return the realm's client profiles. With `include-global-profiles=true` it SHALL include global profiles.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the profiles

### Requirement: Update client profiles
`PUT /admin/realms/{realm}/client-policies/profiles`

The system SHALL replace the realm's client profiles.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200

### Requirement: List client types
`GET /admin/realms/{realm}/client-types`

The system SHALL return the client types available in the realm.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the types

### Requirement: Update client types
`PUT /admin/realms/{realm}/client-types`

The system SHALL replace the realm's client types.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204

### Requirement: Convert a client description
`POST /admin/realms/{realm}/client-description-converter`

The system SHALL convert a client description (JSON, XML, or plain text) into a client representation.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with a client representation

#### Scenario: No matching converter
- **WHEN** no converter matches the body
- **THEN** the response is 404

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot create clients
- **THEN** the response is 403

### Requirement: Get client session stats
`GET /admin/realms/{realm}/client-session-stats`

The system SHALL return a JSON list with, per client, the count of active and offline sessions.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view the realm
- **THEN** the response is 403

### Requirement: List credential registrators
`GET /admin/realms/{realm}/credential-registrators`

The system SHALL return the credential types an administrator can register for users.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view the realm
- **THEN** the response is 403
