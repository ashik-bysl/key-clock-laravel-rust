# realm-keys Specification

## Purpose
Read the realm's signing and encryption keys. Private key material SHALL NOT be returned.

## Requirements

### Requirement: List realm keys
`GET /admin/realms/{realm}/keys`

The system SHALL return the realm's active key ids and its keys with algorithm, type, status, and public certificate.

#### Scenario: Success
- **WHEN** a caller lists
- **THEN** the response is 200 with the key metadata and no private key
