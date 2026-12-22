# client-certificates Specification

## Purpose
Manage a client's certificate and key pair for an attribute such as `jwt.credential` or `saml.signing`. Backed by `src/models/client.rs`. Private keys SHALL only be returned by the generate-and-download requirement.

## Requirements

### Requirement: Get client certificate info
`GET /admin/realms/{realm}/clients/{client-uuid}/certificates/{attr}`

The system SHALL return key info (certificate or public key) stored under the attribute prefix `{attr}`.

#### Scenario: Success
- **WHEN** a caller gets an existing attribute
- **THEN** the response is 200 with the key info

### Requirement: Download a client keystore
`POST /admin/realms/{realm}/clients/{client-uuid}/certificates/{attr}/download`

The system SHALL return a keystore file holding the stored certificate, in the format and with the passwords from the body.

#### Scenario: Success
- **WHEN** a caller posts a key store config
- **THEN** the response is 200 with the keystore file

### Requirement: Generate a client certificate
`POST /admin/realms/{realm}/clients/{client-uuid}/certificates/{attr}/generate`

The system SHALL generate a new key pair and certificate, store them under the attribute, and return the key info.

#### Scenario: Success
- **WHEN** a caller posts
- **THEN** the response is 200 with the new key info

### Requirement: Generate and download a client keystore
`POST /admin/realms/{realm}/clients/{client-uuid}/certificates/{attr}/generate-and-download`

The system SHALL generate a new key pair and certificate, store them, and return a keystore file with the private key.

#### Scenario: Success
- **WHEN** a caller posts a key store config
- **THEN** the response is 200 with the keystore file

### Requirement: Upload a client certificate with key
`POST /admin/realms/{realm}/clients/{client-uuid}/certificates/{attr}/upload`

The system SHALL store the uploaded certificate or key under the attribute and return the key info.

#### Scenario: Success
- **WHEN** a caller uploads a valid file
- **THEN** the response is 200 with the key info

### Requirement: Upload a client certificate only
`POST /admin/realms/{realm}/clients/{client-uuid}/certificates/{attr}/upload-certificate`

The system SHALL store the uploaded certificate without a private key and return the key info.

#### Scenario: Success
- **WHEN** a caller uploads a valid certificate
- **THEN** the response is 200 with the key info

### Requirement: Upload an identity provider certificate
`POST /admin/realms/{realm}/identity-provider/upload-certificate`

The system SHALL read an uploaded certificate, prepare the JWKS or public key, and return the config values to store on an identity provider.

#### Scenario: Success
- **WHEN** a caller uploads a valid file
- **THEN** the response is 200 with the prepared values
