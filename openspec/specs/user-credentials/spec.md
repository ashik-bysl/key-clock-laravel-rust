# user-credentials Specification

## Purpose
Manage a user's credentials and send credential-related emails. Backed by `src/models/credential.rs`.

## Requirements

### Requirement: List credential types in user storage
`GET /admin/realms/{realm}/users/{user-id}/configured-user-storage-credential-types`

The system SHALL return the credential types provided by the storage that holds the user.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the type names

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view the user
- **THEN** the response is 403

### Requirement: List user credentials
`GET /admin/realms/{realm}/users/{user-id}/credentials`

The system SHALL return the user's credentials. Secret data (hash, salt) SHALL NOT be returned.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the credentials

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view the user
- **THEN** the response is 403

### Requirement: Delete a credential
`DELETE /admin/realms/{realm}/users/{user-id}/credentials/{credentialId}`

The system SHALL delete the credential.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204

#### Scenario: Unknown credential
- **WHEN** the credential does not exist
- **THEN** the response is 404

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage users in the realm
- **THEN** the response is 403

### Requirement: Move a credential after another
`POST /admin/realms/{realm}/users/{user-id}/credentials/{credentialId}/moveAfter/{newPreviousCredentialId}`

The system SHALL place the credential directly after the other credential in the user's order.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the order changes

#### Scenario: Unknown credential
- **WHEN** the credential does not exist
- **THEN** the response is 404

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage users in the realm
- **THEN** the response is 403

### Requirement: Move a credential to first
`POST /admin/realms/{realm}/users/{user-id}/credentials/{credentialId}/moveToFirst`

The system SHALL place the credential first in the user's order.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the credential is first

#### Scenario: Unknown credential
- **WHEN** the credential does not exist
- **THEN** the response is 404

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage users in the realm
- **THEN** the response is 403

### Requirement: Set a credential label
`PUT /admin/realms/{realm}/users/{user-id}/credentials/{credentialId}/userLabel`

The system SHALL set the credential's user label from the plain-text body.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the label is stored

#### Scenario: Unknown credential
- **WHEN** the credential does not exist
- **THEN** the response is 404

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage users in the realm
- **THEN** the response is 403

### Requirement: Disable credential types
`PUT /admin/realms/{realm}/users/{user-id}/disable-credential-types`

The system SHALL disable all of the user's credentials of the listed types.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage users in the realm
- **THEN** the response is 403

### Requirement: Send an execute-actions email
`PUT /admin/realms/{realm}/users/{user-id}/execute-actions-email`

The system SHALL email the user a link to run the listed required actions. `client_id`, `redirect_uri`, and `lifespan` SHALL tune the link.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and one email is sent

#### Scenario: Bad request
- **WHEN** the actions or redirect are invalid
- **THEN** the response is 400

#### Scenario: Unknown user
- **WHEN** the user does not exist
- **THEN** the response is 404

#### Scenario: Server failure
- **WHEN** the email cannot be sent
- **THEN** the response is 500

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage users in the realm
- **THEN** the response is 403

### Requirement: Reset a password
`PUT /admin/realms/{realm}/users/{user-id}/reset-password`

The system SHALL set a new password from the credential in the body. The password SHALL NOT be returned or logged. A `temporary` credential SHALL force a change at next login.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the old password stops working

#### Scenario: Bad request
- **WHEN** the password breaks the realm password policy, is empty or over 1000 characters, or the credential type is not `password`
- **THEN** the response is 400, the `errorMessage` names the failing rule, and the old password keeps working

#### Scenario: User of another realm
- **WHEN** the user belongs to a different realm or does not exist
- **THEN** the response is 404

#### Scenario: Server failure
- **WHEN** the credential cannot be stored
- **THEN** the response is 500

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage users in the realm
- **THEN** the response is 403

### Requirement: Send a reset-password email
`PUT /admin/realms/{realm}/users/{user-id}/reset-password-email`

The system SHALL email the user a link to reset their password. `client_id` and `redirect_uri` SHALL tune the link.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and one email is sent

#### Scenario: Bad request
- **WHEN** the user has no email or the redirect is invalid
- **THEN** the response is 400

#### Scenario: Unknown user
- **WHEN** the user does not exist
- **THEN** the response is 404

#### Scenario: Server failure
- **WHEN** the email cannot be sent
- **THEN** the response is 500

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage users in the realm
- **THEN** the response is 403

### Requirement: Send a verify-email email
`PUT /admin/realms/{realm}/users/{user-id}/send-verify-email`

The system SHALL email the user a link to verify their address. `client_id`, `redirect_uri`, and `lifespan` SHALL tune the link.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and one email is sent

#### Scenario: Bad request
- **WHEN** the user has no email or the redirect is invalid
- **THEN** the response is 400

#### Scenario: Server failure
- **WHEN** the email cannot be sent
- **THEN** the response is 500

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage users in the realm
- **THEN** the response is 403
