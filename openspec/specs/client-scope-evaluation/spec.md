# client-scope-evaluation Specification

## Purpose
Show what tokens, mappers, and roles a client would get for a chosen scope and user. Read-only. Backed by `src/models/client.rs`, `src/models/client_scope.rs`, `src/models/protocol_mapper.rs`.

## Requirements

### Requirement: Generate an example access token
`GET /admin/realms/{realm}/clients/{client-uuid}/evaluate-scopes/generate-example-access-token`

The system SHALL return the payload of an access token for `userId`, `scope`, and `audience`, without issuing a real token.

#### Scenario: Success
- **WHEN** a caller passes a user id and scope
- **THEN** the response is 200 with the token payload

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view the client
- **THEN** the response is 403

#### Scenario: Unknown client or user
- **WHEN** the client or user does not exist
- **THEN** the response is 404

### Requirement: Generate an example ID token
`GET /admin/realms/{realm}/clients/{client-uuid}/evaluate-scopes/generate-example-id-token`

The system SHALL return the payload of an ID token for `userId`, `scope`, and `audience`.

#### Scenario: Success
- **WHEN** a caller passes a user id and scope
- **THEN** the response is 200 with the token payload

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view the client
- **THEN** the response is 403

#### Scenario: Unknown client or user
- **WHEN** the client or user does not exist
- **THEN** the response is 404

### Requirement: Generate an example SAML response
`GET /admin/realms/{realm}/clients/{client-uuid}/evaluate-scopes/generate-example-saml-response`

The system SHALL return a JSON payload with an example SAML response for `userId`, `scope`, and `audience`.

#### Scenario: Success
- **WHEN** a caller passes a user id and scope
- **THEN** the response is 200 with the payload

### Requirement: Generate an example user info
`GET /admin/realms/{realm}/clients/{client-uuid}/evaluate-scopes/generate-example-userinfo`

The system SHALL return the payload of a user info response for `userId` and `scope`.

#### Scenario: Success
- **WHEN** a caller passes a user id and scope
- **THEN** the response is 200 with the payload

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view the client
- **THEN** the response is 403

### Requirement: List evaluated protocol mappers
`GET /admin/realms/{realm}/clients/{client-uuid}/evaluate-scopes/protocol-mappers`

The system SHALL list the protocol mappers used when generating tokens for the client under the given `scope`.

#### Scenario: Success
- **WHEN** a caller passes a scope
- **THEN** the response is 200 with the mappers

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view the client
- **THEN** the response is 403

### Requirement: List granted scope-mapping roles
`GET /admin/realms/{realm}/clients/{client-uuid}/evaluate-scopes/scope-mappings/{roleContainerId}/granted`

The system SHALL return the effective roles of the role container that the client has scope for, under the given `scope`.

#### Scenario: Success
- **WHEN** a caller passes a role container id
- **THEN** the response is 200 with the granted roles

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view the client
- **THEN** the response is 403

### Requirement: List not-granted scope-mapping roles
`GET /admin/realms/{realm}/clients/{client-uuid}/evaluate-scopes/scope-mappings/{roleContainerId}/not-granted`

The system SHALL return the roles of the container that the client has no scope for and cannot use.

#### Scenario: Success
- **WHEN** a caller passes a role container id
- **THEN** the response is 200 with the roles

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view the client
- **THEN** the response is 403
