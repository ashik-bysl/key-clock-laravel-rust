# client-sessions-and-nodes Specification

## Purpose
Report sessions of a client, manage its cluster nodes, and push its revocation policy. Backed by `src/models/client_session.rs` and `src/models/user_session.rs`.

## Requirements

### Requirement: Count client sessions
`GET /admin/realms/{realm}/clients/{client-uuid}/session-count`

The system SHALL return the number of user sessions of the client.

#### Scenario: Success
- **WHEN** a caller gets the count
- **THEN** the response is 200 with a number

### Requirement: List client user sessions
`GET /admin/realms/{realm}/clients/{client-uuid}/user-sessions`

The system SHALL return user sessions of the client, paged by `first` and `max`.

#### Scenario: Success
- **WHEN** a caller lists
- **THEN** the response is 200 with the sessions

#### Scenario: Paging
- **WHEN** a caller passes `first=0&max=5`
- **THEN** the response is 200 with at most 5 sessions

#### Scenario: Empty result
- **WHEN** the client has no sessions
- **THEN** the response is 200 with an empty list

### Requirement: Count client offline sessions
`GET /admin/realms/{realm}/clients/{client-uuid}/offline-session-count`

The system SHALL return the number of offline sessions of the client.

#### Scenario: Success
- **WHEN** a caller gets the count
- **THEN** the response is 200 with a number

### Requirement: List client offline sessions
`GET /admin/realms/{realm}/clients/{client-uuid}/offline-sessions`

The system SHALL return offline sessions of the client, paged by `first` and `max`.

#### Scenario: Success
- **WHEN** a caller lists
- **THEN** the response is 200 with the sessions

#### Scenario: Paging
- **WHEN** a caller passes `first=0&max=5`
- **THEN** the response is 200 with at most 5 sessions

### Requirement: Register a cluster node
`POST /admin/realms/{realm}/clients/{client-uuid}/nodes`

The system SHALL register a cluster node for the client from the node details in the body.

#### Scenario: Success
- **WHEN** a caller posts a valid node
- **THEN** the response is 204 and the node is registered

#### Scenario: Invalid body
- **WHEN** the node host is missing
- **THEN** the response is 400

### Requirement: Unregister a cluster node
`DELETE /admin/realms/{realm}/clients/{client-uuid}/nodes/{node}`

The system SHALL unregister the node from the client.

#### Scenario: Success
- **WHEN** a caller deletes a registered node
- **THEN** the response is 204

### Requirement: Test cluster nodes availability
`GET /admin/realms/{realm}/clients/{client-uuid}/test-nodes-available`

The system SHALL test each registered node by sending a request to its admin URL and return the results.

#### Scenario: Success
- **WHEN** a caller requests the test
- **THEN** the response is 200 with a result per node

### Requirement: Push client revocation policy
`POST /admin/realms/{realm}/clients/{client-uuid}/push-revocation`

The system SHALL push the client's revocation policy to its admin URL, if one is set.

#### Scenario: Success
- **WHEN** the client has an admin URL
- **THEN** the response is 200 with the push result

#### Scenario: No admin URL
- **WHEN** the client has no admin URL
- **THEN** the response is 200 and nothing is pushed
