# identity-provider-mappers Specification

## Purpose
Map attributes and roles from an external identity provider to local users. Backed by `src/models/identity_provider_mapper.rs`.

## Requirements

### Requirement: List mapper types of a provider
`GET /admin/realms/{realm}/identity-provider/instances/{alias}/mapper-types`

The system SHALL return the mapper types the provider supports.

#### Scenario: Success
- **WHEN** a caller lists
- **THEN** the response is 200 with the types

#### Scenario: Types by provider family
- **WHEN** a caller lists
- **THEN** the response is an object keyed by type id with `id`, `name`, `category`, `helpText` and `properties`: three hardcoded types for every provider (`hardcoded-attribute-idp-mapper`, `hardcoded-user-session-attribute-idp-mapper`, `oidc-hardcoded-role-idp-mapper`), plus three `oidc-` types for `oidc`, `keycloak-oidc` and the social providers, or three `saml-` types for `saml`

#### Scenario: Unknown provider
- **WHEN** the alias does not exist in the realm
- **THEN** the response is 404 `Identity provider not found.`

### Requirement: List mappers of a provider
`GET /admin/realms/{realm}/identity-provider/instances/{alias}/mappers`

The system SHALL return the mappers of the provider.

#### Scenario: Success
- **WHEN** a caller lists
- **THEN** the response is 200 with the mappers

#### Scenario: No mappers
- **WHEN** the provider has none
- **THEN** the response is 200 with an empty list

#### Scenario: Order and shape
- **WHEN** a caller lists
- **THEN** mappers are ordered by name then id, each `{id, name, identityProviderAlias, identityProviderMapper, config}`

### Requirement: Add a mapper to a provider
`POST /admin/realms/{realm}/identity-provider/instances/{alias}/mappers`

The system SHALL create a mapper from the representation.

#### Scenario: Success
- **WHEN** a caller posts a valid mapper
- **THEN** the response is 201 with an empty body and a `Location` header ending in the mapper id

#### Scenario: Invalid mapper
- **WHEN** the body is not an object, the name is missing, empty, over 255 characters or has NUL, the type is missing or not a type of the provider's family, or the config is not valid text values (at most 200 entries)
- **THEN** the response is 400 and nothing is stored

#### Scenario: Name used
- **WHEN** another mapper of the provider has the name
- **THEN** the response is 409 `Identity provider mapper already exists.`

#### Scenario: Unknown provider
- **WHEN** the alias does not exist in the realm
- **THEN** the response is 404 `Identity provider not found.`

### Requirement: Get a provider mapper by id
`GET /admin/realms/{realm}/identity-provider/instances/{alias}/mappers/{id}`

The system SHALL return the mapper with the given id.

#### Scenario: Success
- **WHEN** a caller gets an existing mapper
- **THEN** the response is 200 with the mapper

#### Scenario: Unknown mapper
- **WHEN** the id does not exist under that provider in the realm
- **THEN** the response is 404 `Identity provider mapper not found.`

### Requirement: Update a provider mapper
`PUT /admin/realms/{realm}/identity-provider/instances/{alias}/mappers/{id}`

The system SHALL update the mapper from the representation.

#### Scenario: Success
- **WHEN** a caller puts a valid representation
- **THEN** the response is 204 and the changes are stored

#### Scenario: Whole replace
- **WHEN** a caller puts a representation
- **THEN** the name, the type and the whole config are replaced; keeping its own name is allowed

#### Scenario: Invalid or used
- **WHEN** the body is invalid, or another mapper of the provider has the name
- **THEN** the response is 400 or 409 and nothing changes

#### Scenario: Unknown mapper
- **WHEN** the id does not exist under that provider in the realm
- **THEN** the response is 404 `Identity provider mapper not found.`

### Requirement: Delete a provider mapper
`DELETE /admin/realms/{realm}/identity-provider/instances/{alias}/mappers/{id}`

The system SHALL delete the mapper.

#### Scenario: Success
- **WHEN** a caller deletes an existing mapper
- **THEN** the response is 204 and the mapper is gone

#### Scenario: Unknown mapper
- **WHEN** the id does not exist under that provider in the realm
- **THEN** the response is 404 `Identity provider mapper not found.`

