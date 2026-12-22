# users Specification

## Purpose
Create, find, read, change, and delete users of a realm. Backed by `src/models/user_entity.rs` and `src/models/user_attribute.rs`.

## Requirements

### Requirement: List users
`GET /admin/realms/{realm}/users`

The system SHALL return users of the realm filtered by `username`, `email`, `firstName`, `lastName`, `search`, `exact`, `enabled`, `emailVerified`, `idpAlias`, `idpUserId`, `createdAfter`, `createdBefore`, or attribute query `q`, paged by `first` and `max`. With `briefRepresentation=true` it SHALL return a reduced form.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the matching page

#### Scenario: Paging
- **WHEN** a caller lists with `first=10&max=5`
- **THEN** the response is 200 with at most 5 users starting at offset 10

#### Scenario: Unparsable filter
- **WHEN** `createdAfter` or `createdBefore` is neither epoch milliseconds nor `yyyy-MM-dd`, or a `q` pair is not `key:value`
- **THEN** the response is 400

#### Scenario: Unknown realm
- **WHEN** the realm does not exist
- **THEN** the response is 404

#### Scenario: Empty result
- **WHEN** no user matches the filters
- **THEN** the response is 200 with an empty list

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view users
- **THEN** the response is 403

### Requirement: Count users
`GET /admin/realms/{realm}/users/count`

The system SHALL return the number of users matching the same filters as the list. Filters are `search`, `q`, `username`, `email`, `firstName`, `lastName`, `enabled`, `emailVerified`, `exact`, `idpAlias`, `idpUserId`, `createdAfter`, `createdBefore`.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the count

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view users
- **THEN** the response is 403

### Requirement: Create a user
`POST /admin/realms/{realm}/users`

The system SHALL create a user from a user representation. The username MUST be unique in the realm.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 201 and the new user exists

#### Scenario: Bad request
- **WHEN** the representation is invalid
- **THEN** the response is 400

#### Scenario: Duplicate user
- **WHEN** the username is already used, or the email is already used while the realm disallows duplicate emails
- **THEN** the response is 409

#### Scenario: Server failure
- **WHEN** the user cannot be stored
- **THEN** the response is 500

#### Scenario: Username and email are stored lowercase
- **WHEN** a user is created with `Jo` and `Jo@Example.com`
- **THEN** the stored username is `jo`, the email is `jo@example.com`, and a later `JO` conflicts

#### Scenario: Unstorable values
- **WHEN** a value is too long, holds a NUL or control character, or has the wrong type
- **THEN** the response is 400 with an `errorMessage`

#### Scenario: Password breaks the realm policy
- **WHEN** a password credential breaks the realm password policy
- **THEN** the response is 400 and no user is created

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage users in the realm
- **THEN** the response is 403

### Requirement: Get a user
`GET /admin/realms/{realm}/users/{user-id}`

The system SHALL return the user. With `userProfileMetadata=true` it SHALL include user profile metadata.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the user

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view the user
- **THEN** the response is 403

### Requirement: Update a user
`PUT /admin/realms/{realm}/users/{user-id}`

The system SHALL update the user from the representation.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the changes are stored

#### Scenario: Bad request
- **WHEN** the representation is invalid
- **THEN** the response is 400

#### Scenario: Duplicate user
- **WHEN** the new username or email belongs to another user
- **THEN** the response is 409

#### Scenario: Server failure
- **WHEN** the update fails
- **THEN** the response is 500

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage users in the realm
- **THEN** the response is 403

### Requirement: Delete a user
`DELETE /admin/realms/{realm}/users/{user-id}`

The system SHALL delete the user.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the user no longer exists

#### Scenario: Bad request
- **WHEN** the user cannot be deleted
- **THEN** the response is 400

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage users in the realm
- **THEN** the response is 403

### Requirement: Get unmanaged attributes
`GET /admin/realms/{realm}/users/{user-id}/unmanagedAttributes`

The system SHALL return the user's attributes that are not defined in the user profile.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with a map of attributes

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view the user
- **THEN** the response is 403
