# realm-localization Specification

## Purpose
Manage per-locale message overrides of a realm. No model exists yet; table `realm_localizations` (migration `2026_12_21_000049`).

## Requirements

### Requirement: List realm locales
`GET /admin/realms/{realm}/localization`

The system SHALL return the locales that have overrides in the realm.

#### Scenario: Locales returned
- **WHEN** a permitted caller lists locales
- **THEN** the response is 200 with the locale codes

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view the realm
- **THEN** the response is 403

### Requirement: Get messages of a locale
`GET /admin/realms/{realm}/localization/{locale}`

The system SHALL return the key-to-text overrides for the locale. With `useRealmDefaultLocaleFallback=true` it SHALL fall back to the realm default locale when the locale has none.

#### Scenario: Overrides returned
- **WHEN** a permitted caller gets an existing locale
- **THEN** the response is 200 with a map of keys to texts

#### Scenario: Fallback to default locale
- **WHEN** the locale has no overrides and `useRealmDefaultLocaleFallback=true`
- **THEN** the response is 200 with the default locale's overrides

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view the realm
- **THEN** the response is 403

### Requirement: Import messages for a locale
`POST /admin/realms/{realm}/localization/{locale}`

The system SHALL import a JSON object of key-to-text pairs as overrides for the locale.

#### Scenario: Messages imported
- **WHEN** a permitted caller posts a valid JSON object
- **THEN** the response is 204 and the overrides are stored

#### Scenario: Bad body
- **WHEN** the body is not a JSON object of strings
- **THEN** the response is 400

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage the realm
- **THEN** the response is 403

### Requirement: Delete messages of a locale
`DELETE /admin/realms/{realm}/localization/{locale}`

The system SHALL delete all overrides of the locale.

#### Scenario: Locale cleared
- **WHEN** a permitted caller deletes an existing locale
- **THEN** the response is 204

#### Scenario: Unknown locale
- **WHEN** the locale has no overrides
- **THEN** the response is 404

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage the realm
- **THEN** the response is 403

### Requirement: Get one message
`GET /admin/realms/{realm}/localization/{locale}/{key}`

The system SHALL return the override text for the key as plain text.

#### Scenario: Text returned
- **WHEN** a permitted caller gets an existing key
- **THEN** the response is 200 with the text

#### Scenario: Unknown key
- **WHEN** the key has no override
- **THEN** the response is 404

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view the realm
- **THEN** the response is 403

### Requirement: Set one message
`PUT /admin/realms/{realm}/localization/{locale}/{key}`

The system SHALL store the plain-text body as the override for the key.

#### Scenario: Text stored
- **WHEN** a permitted caller puts a text body
- **THEN** the response is 204 and the key holds the text

#### Scenario: Bad body
- **WHEN** the body is invalid
- **THEN** the response is 400

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage the realm
- **THEN** the response is 403

### Requirement: Delete one message
`DELETE /admin/realms/{realm}/localization/{locale}/{key}`

The system SHALL delete the override for the key.

#### Scenario: Key deleted
- **WHEN** a permitted caller deletes an existing key
- **THEN** the response is 204

#### Scenario: Unknown key
- **WHEN** the key has no override
- **THEN** the response is 404

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage the realm
- **THEN** the response is 403
