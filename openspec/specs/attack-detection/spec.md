# attack-detection Specification

## Purpose
Inspect and clear brute-force login failure records. Backed by table `username_login_failure` (migration `2026_12_21_000091`); no model exists for it yet. Users come from `src/models/user_entity.rs`.

## Requirements

### Requirement: Clear login failures for all users
`DELETE /admin/realms/{realm}/attack-detection/brute-force/users`

The system SHALL clear all recorded login failures of the realm, which also releases locked users.

#### Scenario: Success
- **WHEN** a caller deletes
- **THEN** the response is 204 and no user has recorded failures

### Requirement: Get brute-force status of a user
`GET /admin/realms/{realm}/attack-detection/brute-force/users/{userId}`

The system SHALL return the user's brute-force status: failure count, last failure time, and whether the user is disabled by detection.

#### Scenario: Success
- **WHEN** a caller gets a user's status
- **THEN** the response is 200 with the status

#### Scenario: No failures
- **WHEN** the user has no recorded failures
- **THEN** the response is 200 with a zero failure count

### Requirement: Clear login failures for a user
`DELETE /admin/realms/{realm}/attack-detection/brute-force/users/{userId}`

The system SHALL clear the user's recorded login failures, which also releases the user if locked.

#### Scenario: Success
- **WHEN** a caller deletes
- **THEN** the response is 204 and the user's failure count is zero
