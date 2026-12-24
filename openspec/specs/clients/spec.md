# clients Specification

## Purpose
Create, find, read, change, and delete clients of a realm, and read client-level details. Backed by `src/models/client.rs`.

## Requirements

### Requirement: List clients
`GET /admin/realms/{realm}/clients`

The system SHALL return clients of the realm, filtered by `clientId`, `search`, `q`, or `viewableOnly`, paged by `first` and `max`.

#### Scenario: Success
- **WHEN** a caller lists with `clientId=web&search=true`
- **THEN** the response is 200 with matching clients

#### Scenario: Paging
- **WHEN** a caller lists with `first=0&max=2`
- **THEN** the response is 200 with at most 2 clients

#### Scenario: Empty result
- **WHEN** no client matches
- **THEN** the response is 200 with an empty list

#### Scenario: Unparsable filter
- **WHEN** a `q` pair is not `key:value`, or a filter holds a NUL
- **THEN** the response is 400

#### Scenario: Unknown realm
- **WHEN** the realm does not exist
- **THEN** the response is 404

#### Scenario: Viewable only
- **WHEN** `viewableOnly=true` and the caller can view some clients
- **THEN** the response is 200 with only those clients

### Requirement: Create a client
`POST /admin/realms/{realm}/clients`

The system SHALL create a client from a client representation. The `clientId` MUST be unique in the realm.

#### Scenario: Success
- **WHEN** a caller posts a valid representation
- **THEN** the response is 201 and the client exists

#### Scenario: Duplicate client id
- **WHEN** the `clientId` is already used
- **THEN** the response is 409 and nothing is created

#### Scenario: Invalid body
- **WHEN** a value is too long, holds a NUL, or has the wrong type
- **THEN** the response is 400 with an `errorMessage` and nothing is created

#### Scenario: Secret by client type
- **WHEN** a confidential client is created without a secret
- **THEN** a 32-character secret is generated; public and bearer-only clients have none

#### Scenario: Authorization services
- **WHEN** the body has `authorizationServicesEnabled: true`
- **THEN** the client gets a resource server; a non-boolean value is 400, and a public or bearer-only client is 400 `Authorization services need a confidential client.` with nothing created

### Requirement: Get a client
`GET /admin/realms/{realm}/clients/{client-uuid}`

The system SHALL return the representation of the client.

#### Scenario: Success
- **WHEN** a caller gets an existing client
- **THEN** the response is 200 with the client

#### Scenario: Client of another realm
- **WHEN** the client belongs to a different realm
- **THEN** the response is 404 with `Client not found.`

### Requirement: Update a client
`PUT /admin/realms/{realm}/clients/{client-uuid}`

The system SHALL update the client from the representation.

#### Scenario: Success
- **WHEN** a caller puts a valid representation
- **THEN** the response is 204 and the changes are stored

#### Scenario: Invalid body
- **WHEN** the representation is invalid
- **THEN** the response is 400

#### Scenario: Duplicate client id
- **WHEN** the new `clientId` belongs to another client
- **THEN** the response is 409

#### Scenario: Secret ignored
- **WHEN** the body carries a `secret`
- **THEN** the stored secret does not change

#### Scenario: Authorization services
- **WHEN** the body has `authorizationServicesEnabled`
- **THEN** `true` creates the resource server if missing and `false` removes it with everything under it; making a client with a resource server public or bearer-only is 400 `Authorization services need a confidential client.` and changes nothing; the client representation shows the flag

### Requirement: Delete a client
`DELETE /admin/realms/{realm}/clients/{client-uuid}`

The system SHALL delete the client.

#### Scenario: Success
- **WHEN** a caller deletes an existing client
- **THEN** the response is 204 and the client no longer exists

#### Scenario: Protected client
- **WHEN** the client is `admin-cli` of the master realm
- **THEN** the response is 400 and the client remains

#### Scenario: Client of another realm
- **WHEN** the client belongs to a different realm
- **THEN** the response is 404

### Requirement: Get the service account user
`GET /admin/realms/{realm}/clients/{client-uuid}/service-account-user`

The system SHALL return the user dedicated to the client's service account.

#### Scenario: Success
- **WHEN** the client has service accounts enabled
- **THEN** the response is 200 with the service account user

### Requirement: Get client installation settings
`GET /admin/realms/{realm}/clients/{client-uuid}/installation/providers/{providerId}`

The system SHALL return the installation snippet or config of the given provider for the client.

#### Scenario: Success
- **WHEN** a caller requests an existing provider
- **THEN** the response is 200 with the provider's output

### Requirement: Get client management permissions
`GET /admin/realms/{realm}/clients/{client-uuid}/management/permissions`

The system SHALL return whether fine-grained permissions are enabled for the client, with their references.

#### Scenario: Success
- **WHEN** a caller gets the reference
- **THEN** the response is 200 with a management permission reference

### Requirement: Set client management permissions
`PUT /admin/realms/{realm}/clients/{client-uuid}/management/permissions`

The system SHALL enable or disable fine-grained permissions for the client and return the resulting reference.

#### Scenario: Success
- **WHEN** a caller puts a reference with `enabled=true`
- **THEN** the response is 200 with the updated reference
