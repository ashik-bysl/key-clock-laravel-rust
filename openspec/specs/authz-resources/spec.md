# authz-resources Specification

## Purpose
Manage protected resources of a client's resource server. Backed by `src/models/resource_server_resource.rs` and `src/models/resource_attribute.rs`.

## Requirements

### Requirement: List resources
`GET /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/resource`

The system SHALL return resources filtered by `name`, `exactName`, `uri`, `matchingUri`, `owner`, `type`, `scope`, or `_id`, paged by `first` and `max`. With `deep=true` it SHALL include full detail.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the resources

#### Scenario: Paging
- **WHEN** a caller passes `first=0&max=5`
- **THEN** the response is 200 with at most 5 entries

#### Scenario: Filters
- **WHEN** a caller passes filters
- **THEN** `name` is a case-insensitive substring (an exact match with `exactName=true`), `uri`, `owner`, `type` and `_id` are exact, `scope` matches a linked scope by id or by name, filters combine with AND, and `matchingUri` is accepted but wildcard URI matching is not built; a NUL in a filter is 400

#### Scenario: Order and paging
- **WHEN** a caller lists
- **THEN** resources are ordered by name then id, `max` defaults to 100 and is at most 1000, and a bad or negative `first` or `max` falls back to its default

#### Scenario: Brief and detail form
- **WHEN** a caller lists without `deep=true`
- **THEN** each resource is `{_id, name, type, icon_uri, displayName, ownerManagedAccess, owner: {id}, uris}` with empty fields left out; with `deep=true` it also has `scopes` and `attributes`, each left out when empty

#### Scenario: No resource server or client
- **WHEN** the client has no resource server, or does not exist in the realm
- **THEN** the response is 404 `Resource server not found.` or `Client not found.`

### Requirement: Create a resource
`POST /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/resource`

The system SHALL create a resource from the representation.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 201 with the detail form as the body and a `Location` header, and the resource exists

#### Scenario: Bad request
- **WHEN** the representation is invalid
- **THEN** the response is 400

#### Scenario: Body rules
- **WHEN** a caller posts a resource
- **THEN** `name` is required (1 to 255 characters, no NUL); `type`, `icon_uri` and `displayName` are null or text of at most 255 characters; `ownerManagedAccess` is a boolean; `uris` is a list of at most 1000 texts (the deprecated `uri` is used when `uris` is absent), duplicates dropped; `scopes` is a list of at most 1000 objects with an `id` or a `name`; `attributes` is an object of at most 1000 keys to lists of texts, at most 1000 values in all; `_id` and unknown fields are ignored

#### Scenario: Owner
- **WHEN** the body has `owner` as text or as an object with an `id`
- **THEN** that is the owner; without it the owner is the resource server id (the client uuid)

#### Scenario: Scopes by id or name
- **WHEN** a scope has an `id`
- **THEN** it must be a scope of this resource server, else 400 `Authorization scope not found.`
- **WHEN** a scope has only a `name` that is not yet a scope of the server
- **THEN** that scope is created once, and nothing is created when the request fails

#### Scenario: Name used
- **WHEN** the resource server already has a resource with the same name and owner
- **THEN** the response is 409 `Authorization resource already exists.`; another owner or another resource server is allowed

### Requirement: Search resources by name
`GET /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/resource/search`

The system SHALL return the resource whose name matches `name`.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the resource

#### Scenario: Bad request
- **WHEN** `name` is missing
- **THEN** the response is 400

#### Scenario: No content
- **WHEN** no resource has the name
- **THEN** the response is 204

#### Scenario: Exact match
- **WHEN** a caller searches
- **THEN** the name must match exactly, including letter case, and the resource is returned in the detail form; when two owners share the name the first by id is returned; an empty or NUL-bearing `name` is 400

### Requirement: Get a resource
`GET /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/resource/{resource-id}`

The system SHALL return the resource with the given id.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the resource

#### Scenario: Unknown target
- **WHEN** the resource does not exist
- **THEN** the response is 404

#### Scenario: Detail form and message
- **WHEN** a caller gets a resource
- **THEN** the body is the detail form; a resource that is not in the client's resource server is 404 `Authorization resource not found.`

### Requirement: Update a resource
`PUT /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/resource/{resource-id}`

The system SHALL update the resource from the representation.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the changes are stored

#### Scenario: Unknown target
- **WHEN** the resource does not exist
- **THEN** the response is 404

#### Scenario: Whole replace
- **WHEN** a caller puts a resource
- **THEN** name, type, icon, display name, `ownerManagedAccess`, URIs, scopes and attributes are replaced, a field left out is cleared, and the id and owner stay

#### Scenario: Name used or invalid body
- **WHEN** the new name is used by another resource with the same owner, or the body is invalid
- **THEN** the response is 409 `Authorization resource already exists.` or 400, and nothing changes

### Requirement: Delete a resource
`DELETE /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/resource/{resource-id}`

The system SHALL delete the resource and the permissions that only apply to it.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 204 and the resource is gone

#### Scenario: Unknown target
- **WHEN** the resource does not exist
- **THEN** the response is 404

#### Scenario: Permissions
- **WHEN** a resource is deleted
- **THEN** the permissions (type `resource` or `scope`) linked to it and to no other resource are deleted with everything under them; a permission shared with another resource, any other policy, the scopes and the other resources stay

### Requirement: Get resource attributes
`GET /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/resource/{resource-id}/attributes`

The system SHALL return the resource's attributes.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with a map of attributes

#### Scenario: Shape
- **WHEN** a caller gets the attributes
- **THEN** the body is `{name: [values]}` with values ordered by value, `{}` when none, and an unknown resource is 404 `Authorization resource not found.`

### Requirement: List permissions of a resource
`GET /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/resource/{resource-id}/permissions`

The system SHALL return the permissions that apply to the resource.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the permissions

#### Scenario: Unknown target
- **WHEN** the resource does not exist
- **THEN** the response is 404

#### Scenario: Shape
- **WHEN** a caller lists
- **THEN** only policies of type `resource` or `scope` linked to the resource are returned, ordered by name then id, each `{id, name, description, type, logic, decisionStrategy}`

### Requirement: List scopes of a resource
`GET /admin/realms/{realm}/clients/{client-uuid}/authz/resource-server/resource/{resource-id}/scopes`

The system SHALL return the scopes attached to the resource.

#### Scenario: Success
- **WHEN** a permitted caller sends a valid request
- **THEN** the response is 200 with the scopes

#### Scenario: Unknown target
- **WHEN** the resource does not exist
- **THEN** the response is 404

#### Scenario: Shape
- **WHEN** a caller lists
- **THEN** each scope is `{id, name, iconUri, displayName}` with empty fields left out, ordered by name then id

