# identity-providers Specification

## Purpose
Configure external identity providers of a realm. Backed by `src/models/identity_provider.rs`. Secrets in provider config SHALL be masked in responses.

## Requirements

### Requirement: Import identity provider config
`POST /admin/realms/{realm}/identity-provider/import-config`

The system SHALL read provider settings from a JSON body or a metadata URL and return them as config, without creating a provider.

#### Scenario: Success
- **WHEN** a caller posts valid metadata
- **THEN** the response is 200 with the parsed config

### Requirement: List identity providers
`GET /admin/realms/{realm}/identity-provider/instances`

The system SHALL return the realm's providers, filtered by `search`, `type`, `capability`, or `realmOnly`, paged by `first` and `max`. `briefRepresentation` SHALL control detail.

#### Scenario: Success
- **WHEN** a caller lists with `type=oidc`
- **THEN** the response is 200 with matching providers

#### Scenario: Paging
- **WHEN** a caller passes `first=0&max=5`
- **THEN** the response is 200 with at most 5 providers

#### Scenario: Empty result
- **WHEN** no provider matches
- **THEN** the response is 200 with an empty list

### Requirement: Create an identity provider
`POST /admin/realms/{realm}/identity-provider/instances`

The system SHALL create a provider from the representation. The alias MUST be unique in the realm.

#### Scenario: Provider created
- **WHEN** a caller posts a valid representation
- **THEN** the response is 201 and the provider exists

#### Scenario: Invalid body
- **WHEN** the representation is invalid
- **THEN** the response is 400

#### Scenario: Duplicate alias
- **WHEN** the alias is already used by another provider
- **THEN** the response is 409

### Requirement: Get an identity provider
`GET /admin/realms/{realm}/identity-provider/instances/{alias}`

The system SHALL return the provider with the given alias.

#### Scenario: Success
- **WHEN** a caller gets an existing alias
- **THEN** the response is 200 with the provider

### Requirement: Update an identity provider
`PUT /admin/realms/{realm}/identity-provider/instances/{alias}`

The system SHALL update the provider from the representation.

#### Scenario: Success
- **WHEN** a caller puts a valid representation
- **THEN** the response is 204 and the changes are stored

#### Scenario: Invalid body
- **WHEN** the representation is invalid
- **THEN** the response is 400

#### Scenario: Duplicate alias
- **WHEN** the new alias belongs to another provider
- **THEN** the response is 409

### Requirement: Delete an identity provider
`DELETE /admin/realms/{realm}/identity-provider/instances/{alias}`

The system SHALL delete the provider, its mappers, and its links to users.

#### Scenario: Success
- **WHEN** a caller deletes an existing alias
- **THEN** the response is 200 and the provider is gone

### Requirement: Export provider broker config
`GET /admin/realms/{realm}/identity-provider/instances/{alias}/export`

The system SHALL return the provider's public broker configuration, in the format given by `format`.

#### Scenario: Success
- **WHEN** a caller passes `format=saml-descriptor`
- **THEN** the response is 200 with the exported document

### Requirement: Get identity provider management permissions
`GET /admin/realms/{realm}/identity-provider/instances/{alias}/management/permissions`

The system SHALL return whether fine-grained permissions are enabled for the provider, with their references.

#### Scenario: Success
- **WHEN** a caller gets the reference
- **THEN** the response is 200 with a management permission reference

### Requirement: Set identity provider management permissions
`PUT /admin/realms/{realm}/identity-provider/instances/{alias}/management/permissions`

The system SHALL enable or disable fine-grained permissions for the provider and return the resulting reference.

#### Scenario: Success
- **WHEN** a caller puts a reference with `enabled=true`
- **THEN** the response is 200 with the updated reference

### Requirement: Reload provider keys
`GET /admin/realms/{realm}/identity-provider/instances/{alias}/reload-keys`

The system SHALL reload the provider's keys from its configured source, if the provider supports it.

#### Scenario: Success
- **WHEN** a caller requests a reload on a supporting provider
- **THEN** the response is 200 with a boolean result

### Requirement: Get an identity provider factory
`GET /admin/realms/{realm}/identity-provider/providers/{provider_id}`

The system SHALL return the factory description for the provider type, such as `oidc` or `saml`.

#### Scenario: Success
- **WHEN** a caller passes a known provider id
- **THEN** the response is 200 with the factory

### Requirement: Upload an identity provider certificate
`POST /admin/realms/{realm}/identity-provider/upload-certificate`

The system SHALL read an uploaded certificate, prepare the JWKS or public key, and return the config values to store on an identity provider.

#### Scenario: Success
- **WHEN** a caller uploads a valid file
- **THEN** the response is 200 with the prepared values
