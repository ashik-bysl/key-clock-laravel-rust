# OpenSpec specs for Keycloak Realms and Users

## Intent
`openapi.yaml` is the Keycloak Admin REST API (276 paths). The app is a Keycloak clone in Laravel for Rust; only a `welcome` handler exists. Specs written in OpenSpec format become the contract each handler is built and tested against.

## Goals
- Read `openapi.yaml`, write OpenSpec specs for the Realms Admin (45 ops) and Users (35 ops) tags.
- Prove the format on this slice before the other 18 tags.
- Each requirement is testable: maps to one operation, with Given/When/Then scenarios.

## Non-goals
- No handler, route, or test code in this work.
- No runtime serving of the spec.
- No other tags yet.

## Anti-goals
- Shallow YAML-to-markdown dumps with no real scenarios.
- Specs that drift from the OpenAPI paths, methods, or status codes.

## Constraints
- Folder layout: `openspec/specs/<capability>/spec.md`. Requirements use `### Requirement:` and `#### Scenario:` with WHEN/THEN.
- Install CLI as dev dependency `@fission-ai/openspec` (npm, 2.4.2) to run `openspec init` and `openspec validate`.
- Existing models in `src/models/` and migrations are referenced where a requirement touches a table.

## Approaches
1. One spec per tag (2 big files). Simple, hard to review.
2. **Chosen:** one spec per sub-resource. Small files, match sub-resource handler modules (AGENTS.md).
3. Script-generated. Fast, shallow. Rejected.

## Design
Capabilities (9):
- `realms`: list, import, get, update, delete, partial export/import, logout-all, push-revocation, session delete, SMTP test, users-management-permissions
- `realm-events`: events, admin-events, events config
- `realm-localization`: localization locales and keys
- `realm-defaults`: default groups, default and optional client scopes, group-by-path
- `realm-client-policies`: client-policies, client-types, client-description-converter, client-session-stats, credential-registrators
- `users`: list, count, create, get, update, delete, unmanagedAttributes
- `user-profile`: users/profile, profile/metadata
- `user-credentials`: credentials, reset-password, email actions, move, label, disable types
- `user-sessions-and-links`: sessions, offline-sessions, consents, logout, impersonation, groups, federated identity

Each requirement: one operation, named by what it does. Scenarios cover success, unknown realm (404), no permission (403), and conflict (409) or bad input (400) where OpenAPI lists them. Requirement notes name the backing table/model.

## Left to the builder
- Exact wording of scenarios.
- Final grouping of the few ops that fit two capabilities (my call: put in the one that owns the data).
- Run `openspec validate` and fix until clean.
