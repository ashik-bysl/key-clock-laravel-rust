# identity-providers Specification

## Purpose
Configure external identity providers of a realm. Backed by `src/models/identity_provider.rs`. Secrets in provider config SHALL be masked in responses.

## Requirements

### Requirement: Import identity provider config
`POST /admin/realms/{realm}/identity-provider/import-config`

**Not built.** The route is not served: it reads remote metadata.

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

#### Scenario: Filters and defaults
- **WHEN** a caller passes `search`, `type`, `first` or `max`
- **THEN** `search` is a case-insensitive substring of the alias, `type` is the exact provider type, results are ordered by alias then internal id, `max` defaults to 100 and is at most 1000, and a bad or negative `first` or `max` falls back to its default; `capability` and `realmOnly` are accepted and ignored

#### Scenario: Brief and full
- **WHEN** a caller lists without `briefRepresentation` or with `briefRepresentation=false`
- **THEN** `config` is included; with `briefRepresentation=true` it is left out

#### Scenario: NUL in a filter
- **WHEN** `search` or `type` contains NUL
- **THEN** the response is 400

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

#### Scenario: Created response
- **WHEN** a provider is created
- **THEN** the response is 201 with an empty body and a `Location` header holding the percent-encoded alias

#### Scenario: Provider type
- **WHEN** `providerId` is missing or not a supported type (`oidc`, `keycloak-oidc`, `saml`, `github`, `google`, `facebook`, `microsoft`, `twitter`, `gitlab`, `bitbucket`, `linkedin`, `stackoverflow`, `instagram`, `paypal`, `openshift-v3`, `openshift-v4`)
- **THEN** the response is 400

#### Scenario: Alias and config limits
- **WHEN** the alias is empty, longer than 255 characters or has a slash or NUL, the display name is longer than 255 characters, or the config has more than 200 entries, an empty or oversized key, or a value that is not text, a number or a boolean
- **THEN** the response is 400 and nothing is stored

### Requirement: Get an identity provider
`GET /admin/realms/{realm}/identity-provider/instances/{alias}`

The system SHALL return the provider with the given alias.

#### Scenario: Success
- **WHEN** a caller gets an existing alias
- **THEN** the response is 200 with the provider

#### Scenario: Unknown alias
- **WHEN** the alias does not exist in the realm, or belongs to another realm
- **THEN** the response is 404 `Identity provider not found.`

#### Scenario: Secrets
- **WHEN** a config key contains `secret`, in any letter case
- **THEN** its value is returned as `**********`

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

#### Scenario: Whole replace
- **WHEN** a caller puts a representation
- **THEN** every field and the whole config are replaced; fields and config keys left out are cleared or reset to their defaults

#### Scenario: Masked secret
- **WHEN** a secret key is sent as `**********`
- **THEN** its stored value is kept

#### Scenario: Masked secret and a new destination
- **WHEN** a secret key is sent as `**********` and `clientId`, `clientAuthMethod`, `issuer`, `tokenUrl`, `authorizationUrl`, `jwksUrl`, `userInfoUrl`, `logoutUrl`, `singleSignOnServiceUrl`, `singleLogoutServiceUrl` or `metadataDescriptorUrl` differs from the stored value
- **THEN** the response is 400 `The secret must be entered again when connection settings change.` and nothing changes

#### Scenario: Unsupported fields
- **WHEN** the body has `firstBrokerLoginFlowAlias`, `postBrokerLoginFlowAlias` or `hideOnLogin`
- **THEN** they are ignored: they are neither stored nor returned

#### Scenario: Rename
- **WHEN** the body alias differs from the path alias and is free
- **THEN** the mappers and user links of that alias in the realm move to the new alias, and the same alias in other realms is untouched

#### Scenario: Provider type changed
- **WHEN** `providerId` differs from the stored type
- **THEN** the response is 400 `The provider type cannot be changed.`

#### Scenario: Unknown alias
- **WHEN** the alias does not exist in the realm
- **THEN** the response is 404 `Identity provider not found.`

### Requirement: Delete an identity provider
`DELETE /admin/realms/{realm}/identity-provider/instances/{alias}`

The system SHALL delete the provider, its mappers, and its links to users.

#### Scenario: Success
- **WHEN** a caller deletes an existing alias
- **THEN** the response is 204 and the provider is gone

#### Scenario: Cascade
- **WHEN** a provider is deleted
- **THEN** its config, its mappers with their config, and the user links of its alias in the realm are removed, and nothing of other providers or realms changes

#### Scenario: Unknown alias
- **WHEN** the alias does not exist in the realm
- **THEN** the response is 404 `Identity provider not found.`

### Requirement: Export provider broker config
`GET /admin/realms/{realm}/identity-provider/instances/{alias}/export`

**Not built.** The route is not served: it renders SAML or OIDC descriptors.

The system SHALL return the provider's public broker configuration, in the format given by `format`.

#### Scenario: Success
- **WHEN** a caller passes `format=saml-descriptor`
- **THEN** the response is 200 with the exported document

### Requirement: Get identity provider management permissions
`GET /admin/realms/{realm}/identity-provider/instances/{alias}/management/permissions`

**Not built.** The route is not served: fine-grained permissions are not built.

The system SHALL return whether fine-grained permissions are enabled for the provider, with their references.

#### Scenario: Success
- **WHEN** a caller gets the reference
- **THEN** the response is 200 with a management permission reference

### Requirement: Set identity provider management permissions
`PUT /admin/realms/{realm}/identity-provider/instances/{alias}/management/permissions`

**Not built.** The route is not served: fine-grained permissions are not built.

The system SHALL enable or disable fine-grained permissions for the provider and return the resulting reference.

#### Scenario: Success
- **WHEN** a caller puts a reference with `enabled=true`
- **THEN** the response is 200 with the updated reference

### Requirement: Reload provider keys
`GET /admin/realms/{realm}/identity-provider/instances/{alias}/reload-keys`

**Not built.** The route is not served: it fetches a remote key set.

The system SHALL reload the provider's keys from its configured source, if the provider supports it.

#### Scenario: Success
- **WHEN** a caller requests a reload on a supporting provider
- **THEN** the response is 200 with a boolean result

### Requirement: Get an identity provider factory
`GET /admin/realms/{realm}/identity-provider/providers/{provider_id}`

**Not built.** The route is not served: provider factories are not modelled.

The system SHALL return the factory description for the provider type, such as `oidc` or `saml`.

#### Scenario: Success
- **WHEN** a caller passes a known provider id
- **THEN** the response is 200 with the factory

### Requirement: Upload an identity provider certificate
`POST /admin/realms/{realm}/identity-provider/upload-certificate`

**Not built.** The route is not served: it parses uploaded certificates.

The system SHALL read an uploaded certificate, prepare the JWKS or public key, and return the config values to store on an identity provider.

#### Scenario: Success
- **WHEN** a caller uploads a valid file
- **THEN** the response is 200 with the prepared values
