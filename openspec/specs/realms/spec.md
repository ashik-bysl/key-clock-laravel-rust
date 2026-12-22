# realms Specification

## Purpose
Create, read, update, delete, and operate on realms through the Admin REST API. Backed by the `realm` table (`src/models/realm.rs`).

## Requirements

### Requirement: List accessible realms
`GET /admin/realms`

The system SHALL return the realms the caller may view. With `briefRepresentation=true` it SHALL return a reduced representation (default `false`).

#### Scenario: Caller sees only permitted realms
- **WHEN** a caller who can view realm A but not realm B lists realms
- **THEN** the response is 200 and contains A only

#### Scenario: Caller lacks permission
- **WHEN** the caller has no admin permission
- **THEN** the response is 403

### Requirement: Import a realm
`POST /admin/realms`

The system SHALL create a realm from a full realm representation. The realm name MUST be unique.

#### Scenario: New realm created
- **WHEN** a permitted caller posts a valid representation with an unused name
- **THEN** the response is 201 and the realm exists

#### Scenario: Name already used
- **WHEN** the posted name matches an existing realm
- **THEN** the response is 409 and nothing is created

#### Scenario: Malformed body
- **WHEN** the body is not a valid realm representation
- **THEN** the response is 400

#### Scenario: Name or value the store cannot hold
- **WHEN** the posted name is blank, `.`, `..`, longer than 255 characters, or contains `/` or a control character, or a string value is longer than its column or contains a NUL character
- **THEN** the response is 400 and nothing is created

#### Scenario: Signing key created
- **WHEN** a realm is created
- **THEN** the realm has one active signing key, so a login in it never fails for lack of a key

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot create realms
- **THEN** the response is 403

### Requirement: Get a realm
`GET /admin/realms/{realm}`

The system SHALL return the top-level representation of the realm, without nested users, roles, or clients.

#### Scenario: Realm returned
- **WHEN** a permitted caller gets an existing realm
- **THEN** the response is 200 with the top-level fields only

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view the realm
- **THEN** the response is 403

### Requirement: Update a realm
`PUT /admin/realms/{realm}`

The system SHALL update the top-level fields of the realm. Nested users, roles, and client data in the body SHALL be ignored.

#### Scenario: Realm updated
- **WHEN** a permitted caller puts a valid representation
- **THEN** the response is 204 and the fields are stored

#### Scenario: Unknown realm
- **WHEN** the realm does not exist
- **THEN** the response is 404

#### Scenario: Invalid body
- **WHEN** the body has an invalid value
- **THEN** the response is 400

#### Scenario: Conflict with another realm
- **WHEN** the update renames the realm to a name already in use
- **THEN** the response is 409

#### Scenario: Master realm renamed
- **WHEN** the update renames the `master` realm
- **THEN** the response is 400 and the name is unchanged

#### Scenario: Master realm disabled
- **WHEN** the update sets `enabled` to `false` on the `master` realm
- **THEN** the response is 400 and the realm stays enabled

#### Scenario: Free-form attribute removed
- **WHEN** the body's `attributes` object sets a key to `null`
- **THEN** the response is 204 and that attribute no longer exists

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage the realm
- **THEN** the response is 403

### Requirement: Delete a realm
`DELETE /admin/realms/{realm}`

The system SHALL delete the realm.

#### Scenario: Realm deleted
- **WHEN** a permitted caller deletes an existing realm
- **THEN** the response is 204 and the realm no longer exists

#### Scenario: Unknown realm
- **WHEN** the realm does not exist
- **THEN** the response is 404

#### Scenario: Realm cannot be deleted
- **WHEN** the realm is `master`
- **THEN** the response is 400 and the realm remains

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage the realm
- **THEN** the response is 403

### Requirement: Log out all sessions of a realm
`POST /admin/realms/{realm}/logout-all`

The system SHALL remove all user sessions of the realm.

#### Scenario: Sessions removed
- **WHEN** a permitted caller posts logout-all
- **THEN** the response is 200 and the realm has no user sessions

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage users in the realm
- **THEN** the response is 403

### Requirement: Export part of a realm
`POST /admin/realms/{realm}/partial-export`

The system SHALL return a JSON export of the realm. The `exportClients` and `exportGroupsAndRoles` query flags SHALL control whether clients, and groups and roles, are included.

#### Scenario: Export with clients
- **WHEN** a permitted caller exports with `exportClients=true`
- **THEN** the response is 200 and the JSON includes the realm's clients

#### Scenario: Export without flags
- **WHEN** a permitted caller exports with neither flag
- **THEN** the response is 200 and the JSON omits clients, groups, and roles

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view the realm
- **THEN** the response is 403

### Requirement: Import part of a realm
`POST /admin/realms/{realm}/partialImport`

The system SHALL import entities from a JSON body into the existing realm.

#### Scenario: Entities imported
- **WHEN** a permitted caller posts valid JSON with new entities
- **THEN** the response is 200 and the entities exist

#### Scenario: Entity already exists
- **WHEN** an imported entity clashes with an existing one and no overwrite policy applies
- **THEN** the response is 409

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage the realm
- **THEN** the response is 403

### Requirement: Push realm revocation policy
`POST /admin/realms/{realm}/push-revocation`

The system SHALL push the realm's revocation policy to every client that has an admin URL.

#### Scenario: Policy pushed
- **WHEN** a permitted caller posts push-revocation
- **THEN** the response is 200 and each client with an admin URL receives the policy

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage the realm
- **THEN** the response is 403

### Requirement: Remove a user session
`DELETE /admin/realms/{realm}/sessions/{session}`

The system SHALL remove the given session. With `isOffline=true` it SHALL remove an offline session.

#### Scenario: Session removed
- **WHEN** a permitted caller deletes an existing session
- **THEN** the response is 204 and the session is gone

#### Scenario: Unknown session
- **WHEN** the session id does not exist
- **THEN** the response is 404

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage users in the realm
- **THEN** the response is 403

### Requirement: Test the realm SMTP connection
`POST /admin/realms/{realm}/testSMTPConnection`

The system SHALL attempt a connection with the SMTP settings in the request body (JSON or form-encoded).

#### Scenario: Connection works
- **WHEN** the settings reach a working SMTP server
- **THEN** the response is 204

#### Scenario: Connection fails
- **WHEN** the SMTP server cannot be reached or rejects the settings
- **THEN** the response is 500

### Requirement: Get users-management permissions
`GET /admin/realms/{realm}/users-management-permissions`

The system SHALL return whether fine-grained permissions for user management are enabled, with their references.

#### Scenario: Permissions returned
- **WHEN** a permitted caller gets the reference
- **THEN** the response is 200 with a management permission reference

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage the realm
- **THEN** the response is 403

### Requirement: Set users-management permissions
`PUT /admin/realms/{realm}/users-management-permissions`

The system SHALL enable or disable fine-grained permissions for user management, and return the resulting reference.

#### Scenario: Permissions enabled
- **WHEN** a permitted caller puts a reference with `enabled=true`
- **THEN** the response is 200 with the updated reference

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage the realm
- **THEN** the response is 403
