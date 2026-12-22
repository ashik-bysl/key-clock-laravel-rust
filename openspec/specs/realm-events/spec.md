# realm-events Specification

## Purpose
Read and clear login events and admin events of a realm, and configure event storage. Backed by `src/models/event_entity.rs` and `src/models/admin_event_entity.rs`.

## Requirements

### Requirement: List realm events
`GET /admin/realms/{realm}/events`

The system SHALL return events of the realm, filtered by `client`, `type`, `user`, `ipAddress`, `dateFrom`, `dateTo`, and ordered by `direction`, paged by `first` and `max`.

#### Scenario: Filtered page returned
- **WHEN** a permitted caller lists events with `type=LOGIN&first=0&max=10`
- **THEN** the response is 200 with at most 10 LOGIN events

#### Scenario: No match
- **WHEN** no event matches the filters
- **THEN** the response is 200 with an empty list

#### Scenario: Bad filter value
- **WHEN** a filter value is invalid, such as an unparsable date
- **THEN** the response is 400

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view events
- **THEN** the response is 403

### Requirement: Delete all realm events
`DELETE /admin/realms/{realm}/events`

The system SHALL delete all events of the realm.

#### Scenario: Events cleared
- **WHEN** a permitted caller deletes events
- **THEN** the response is 204 and the realm has no events

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage events
- **THEN** the response is 403

### Requirement: List admin events
`GET /admin/realms/{realm}/admin-events`

The system SHALL return admin events filtered by `authClient`, `authIpAddress`, `authRealm`, `authUser`, `dateFrom`, `dateTo`, `operationTypes`, `resourcePath`, `resourceTypes`, ordered by `direction`, paged by `first` and `max`.

#### Scenario: Filtered page returned
- **WHEN** a permitted caller filters by `operationTypes=CREATE`
- **THEN** the response is 200 with CREATE admin events only

#### Scenario: No match
- **WHEN** no admin event matches
- **THEN** the response is 200 with an empty list

#### Scenario: Bad filter value
- **WHEN** a filter value is invalid
- **THEN** the response is 400

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view events
- **THEN** the response is 403

### Requirement: Delete all admin events
`DELETE /admin/realms/{realm}/admin-events`

The system SHALL delete all admin events of the realm.

#### Scenario: Admin events cleared
- **WHEN** a permitted caller deletes admin events
- **THEN** the response is 204

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage events
- **THEN** the response is 403

### Requirement: Get events configuration
`GET /admin/realms/{realm}/events/config`

The system SHALL return the events provider configuration of the realm.

#### Scenario: Config returned
- **WHEN** a permitted caller gets the config
- **THEN** the response is 200 with the events configuration

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot view events
- **THEN** the response is 403

### Requirement: Update events configuration
`PUT /admin/realms/{realm}/events/config`

The system SHALL store the events configuration (enabled flags, listeners, expiration) on the realm.

#### Scenario: Config updated
- **WHEN** a permitted caller puts a valid configuration
- **THEN** the response is 204 and the realm stores it

#### Scenario: Caller lacks permission
- **WHEN** the caller cannot manage events
- **THEN** the response is 403
