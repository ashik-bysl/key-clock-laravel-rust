# Authz Slice B: Resources Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Let an admin list, search, read, create, change and delete the protected resources of a client's resource server, and read a resource's attributes, scopes and permissions.

**Architecture:** One action module `src/actions/authz/resources.rs` (lookup, filters, JSON, validation, writes) plus two small additions to `links.rs` (`permissions_of_resource`, `scopes_of_resource` helpers). Handler modules `authz_resources` (`index`, `show`, `store`, `update`, `destroy`), `authz_resource_search` (`index`, the odd route) and `authz_resource_links` (`attributes`, `permissions`, `scopes`, the odd routes). Same patterns as slice A (`target` from `handlers/resource_server.rs`, `admin_error`, `lock_realm`, re-read inside the lock, `raw_json`).

**Tech Stack:** Laravel for Rust 0.4 (Postgres), `serde_json`. No new crates, no migration.

**Spec:** `openspec/specs/authz-resources/spec.md`. Conventions: `docs/superpowers/plans/2026-12-24-authz-resource-server-scopes-admin-api.md` (slice A, merged).

## Scope

In (9 routes), all under `/admin/realms/{realm}/clients/{client-uuid}/authz/resource-server`:
- `GET|POST /resource`
- `GET /resource/search`
- `GET|PUT|DELETE /resource/{resource-id}`
- `GET /resource/{resource-id}/attributes`, `/permissions`, `/scopes`

Out: policies, permissions and `settings` (slice C). Permission tickets and UMA resource registration are not built.

## Global Constraints

- Rules from slices 2 to 13 hold: `{realm}` is the realm name; errors are `{"errorMessage": "..."}` through `admin_error`; unknown realm 404 `Realm not found.`; unknown client 404 `Client not found.`; a client with no resource server 404 `Resource server not found.`; a resource that is not in that resource server (another server's resource, NUL, oversized id) 404 `Authorization resource not found.`; never 500; every ordered or paged query ends with `id`; every write runs in `db::transaction` after `lock_realm` (404 `Realm not found.` when it reports the realm gone), re-reading the client, the server and the resource inside, with every check before the first write; a body that is not JSON or is multipart is 400. Tests run with `DATABASE_URL=postgres://postgres:secret@127.0.0.1/laravel cargo test`.
- Storage: `resource_server_resource(id, name, type, icon_uri, owner, resource_server_id, owner_managed_access, display_name)` unique `(name, owner, resource_server_id)`; `resource_uris(resource_id, value)`; `resource_attribute(id, name, value, resource_id)` (one row per value); `resource_scope(resource_id, scope_id)`; `resource_policy(resource_id, policy_id)`; policies in `resource_server_policy`.
- Resource representation: `{_id, name, type, icon_uri, displayName, ownerManagedAccess, owner: {id}, uris}`, as `links::resources_json` already renders it (empty fields and an empty `uris` left out). The detail form (`GET` one, `POST` result, and the list with `deep=true`) adds `scopes` (each as `scopes::scope_json`, ordered `name, id`, left out when empty) and `attributes` (name to array of values, left out when empty). The plain list is the brief form.
- Body of `POST` and `PUT`: `name` required, 1 to 255 characters, no NUL. `type`, `icon_uri`, `displayName` null or text of at most 255 characters without NUL. `ownerManagedAccess` boolean when present, default false. `uris`: array of at most 1000 texts of 1 to 255 characters without NUL, duplicates dropped; the deprecated `uri` text is used as `uris` when `uris` is absent. `scopes`: array of at most 1000 objects, each with `name` (text, same rules as a scope name) or `id`; an `id` must be a scope of this server, else 400 `Authorization scope not found.`; a `name` that is not yet a scope of this server creates that scope. `attributes`: object of at most 1000 keys (key 1 to 255 characters, no NUL) to an array of at most 1000 texts of at most 255 characters without NUL. `owner` (text, or an object with a text `id`, at most 255 characters, no NUL) is read on `POST` only; it defaults to the resource server id (the client uuid). `_id`, `id`, `scopesUma` and anything else are ignored. A wrong type anywhere is 400 and nothing is stored.
- `POST`: 201 with the detail form as the body and a `Location` header ending `/resource/{id}`; a `(name, owner)` pair already used in the server is 409 `Authorization resource already exists.`. `PUT`: replaces name, type, icon_uri, displayName, ownerManagedAccess, uris, scopes and attributes (a field left out is cleared, `ownerManagedAccess` left out is false), keeps the owner; 204; a rename onto a used `(name, owner)` is 409 with nothing changed.
- `DELETE`: 204. It first deletes every permission (policy of type `resource` or `scope`) that is linked to the resource and to no other resource, together with everything under that policy (`purge("resource_server_policy", "id", policy_id)`); any other policy only loses its link. Then it removes the resource with its URIs, attributes, scope links, remaining policy links and permission tickets (`purge("resource_server_resource", "id", resource_id)`). Scopes and other resources stay.
- `GET /resource`: filters `name` (case-insensitive substring, or the exact name when `exactName=true`), `uri` (exact match on one of the resource's URIs), `owner` (exact owner), `type` (exact), `scope` (matches a linked scope by id or by name, within this server), `_id` (exact id); `matchingUri` is accepted and treated as `false` (wildcard URI matching is not built). `first` and `max` through `groups::search::page` (default 100, at most 1000, bad values fall back); `deep=true` gives the detail form, anything else the brief one; ordered `name, id` from the database; a NUL in a filter is 400. Filters combine with AND.
- `GET /resource/search?name=`: the resource whose name equals `name` exactly (the first by `id` when two owners share the name), in the detail form; 204 with no body when none; 400 when `name` is missing, empty or has NUL.
- `GET /resource/{id}`: the detail form. `GET /resource/{id}/attributes`: `{name: [values]}` (`{}` when none), values in stored order by `id`. `GET /resource/{id}/scopes`: the linked scopes as `scope_json`, ordered `name, id`. `GET /resource/{id}/permissions`: policies of type `resource` or `scope` linked through `resource_policy`, as `links::permissions_json`, ordered `name, id`. All three: 404 `Authorization resource not found.` for an unknown resource.
- Rust style, handlers and tests follow `AGENTS.md`: one resource per handler module, standard verbs, comments rare.

## Review Focus

- A client of another realm, a client with no resource server, a resource id of another client's server, `%00`, a 4000-character id: 404 and nothing changes, on every route (read and write). Test: `foreign_clients_servers_and_resources_are_404`.
- Hostile bodies: non-object, 256-character name, NUL, non-boolean `ownerManagedAccess`, `uris` not an array or holding a non-text or an oversized item, more than 1000 items, `scopes` items with neither name nor id, a scope id of another server, `attributes` with non-array values, bad JSON and multipart: 400 on both `POST` and `PUT`, nothing stored (no half-created resource, no stray scope). Test: `invalid_resources_are_400`.
- Uniqueness: the same name with the same owner in one server is 409, with another owner or in another server it is fine; a rename onto a used pair is 409 with nothing changed; a failed create leaves no new scope behind. Test: `resource_names_are_unique_per_owner_and_server`.
- `PUT` replaces the lists: removed URIs, scopes and attributes are gone, kept ones stay once, the owner and the id do not change; a scope named in the body that is new is created once. Test: `an_admin_manages_resources`.
- `DELETE` removes only permissions that apply to this resource alone, keeps those shared with another resource, and leaves scopes and other resources; no 500 with a permission ticket on the resource. Test: `deleting_a_resource_removes_its_own_permissions_only`.
- Filters and paging: each filter alone and combined, `exactName`, the `scope` filter by id and by name, `deep`, bad `first` and `max`, an empty list, another server's resources never listed, one query for URIs (no N+1 per resource). Test: `an_admin_lists_and_searches_resources`.

---

### Task 1: Read resources

**Files:** Create `src/actions/authz/resources.rs`, `src/http/handlers/{authz_resources,authz_resource_search,authz_resource_links}.rs`. Modify `src/actions/authz/{mod,links}.rs`, `src/http/handlers/mod.rs`, `src/routes/keycloak.rs`, `tests/authz_resource_server.rs` (or a new `tests/authz_resources.rs` that copies the fixtures it needs: `admin_token`, `realm_row`, `client_row`, `server_row`, `scope_row`, `resource_row`, `policy_row`, `link`, `count_where`, `names_of`).
**Interfaces:**
- Consumes: slice A's `handlers::resource_server::target`, `resource_server::server_of`, `scopes::{scope_in_server, scope_json}`, `links::{resources_json, permissions_json}`, `groups::search::page`.
- Produces `resources::{resource_in_server(server_id, resource_id) -> Result<Option<ResourceServerResource>>, find(server_id, &Filters, first, max) -> Result<Result<Vec<ResourceServerResource>, String>>, named(server_id, name) -> Result<Option<ResourceServerResource>>, detail_json(&[ResourceServerResource]) -> Result<Vec<Value>>, attributes_of(resource_id) -> Result<Map<String, Value>>}`, `links::{permissions_of_resource(resource_id) -> Result<Vec<ResourceServerPolicy>>, scopes_of_resource(resource_id) -> Result<Vec<ResourceServerScope>>}`; handlers `authz_resources::{index, show}`, `authz_resource_search::index`, `authz_resource_links::{attributes, permissions, scopes}`.
- [ ] **Step 1: Write failing tests**: `an_admin_lists_and_searches_resources` (order; each filter alone and combined; `exactName`; `scope` by id and by name; `deep` adds `scopes` and `attributes`; paging and bad paging; empty list; another server's resources left out; NUL filter 400; search 200, 204, 400), `an_admin_reads_resource_details` (get, `attributes` as a map and `{}`, `scopes`, `permissions` with a policy of another type and another resource's policy left out), the read half of `foreign_clients_servers_and_resources_are_404`, and 401 on every route. Fixture rows go straight into the tables, including `resource_uris`, `resource_attribute`, `resource_scope` and `resource_policy`.
- [ ] **Step 2:** Run `cargo test --test authz_resources`. Expected: new tests FAIL.
- [ ] **Step 3:** Implement the filters as one `ResourceServerResource` query (sub-queries through `db::exists` for `uri` and `scope`) ordered `name, id`; the detail form adds one chunked query for scopes and one for attributes for the whole page (no per-resource query); routes (`/resource/search` registered next to `/resource`, same as slice A's scope search).
- [ ] **Step 4:** Run `cargo test --test authz_resources`. Expected: PASS.
- [ ] **Step 5:** Commit `src tests` with message "read authorization resources".

### Task 2: Write resources

**Files:** Modify `src/actions/authz/resources.rs`, `src/http/handlers/authz_resources.rs`, routes, tests.
**Interfaces:**
- Consumes: Task 1 lookups and JSON, `scopes::{validate_scope, scope_named}`, `lock_realm`, `purge` from `actions::realms::lifecycle`.
- Produces `resources::validate_resource(&Value) -> Result<ResourceInput, String>`, `resources::ResourceOutcome { Saved(ResourceServerResource), NameUsed, NoServer, NoResource, NoScope }`, `resources::{create_resource, update_resource, delete_resource}`; handlers `authz_resources::{store, update, destroy}`.
- [ ] **Step 1: Write failing tests**: `an_admin_manages_resources` (201 with the detail body and `Location`; owner default and owner given; new scope names created once and existing ones reused; `PUT` 204 replaces the lists and clears a field left out; 204 on delete), `resource_names_are_unique_per_owner_and_server`, `deleting_a_resource_removes_its_own_permissions_only` (an own permission with an associated policy row, a permission shared with another resource, a plain policy, a permission ticket; scopes and the other resource stay), `invalid_resources_are_400`, the write half of `foreign_clients_servers_and_resources_are_404`.
- [ ] **Step 2:** Run. Expected: new tests FAIL.
- [ ] **Step 3:** Implement: validate before the lock; then one transaction with `lock_realm`, the client, server and resource re-read, scope ids checked and the `(name, owner)` check before the first write; new scope names are created inside the same transaction (a 409 or 400 later leaves none); lists are replaced by deleting the resource's own `resource_uris`, `resource_attribute` and `resource_scope` rows and inserting the new ones; delete follows the Global Constraints order.
- [ ] **Step 4:** Run `cargo test --test authz_resources --test authz_resource_server`. Expected: PASS.
- [ ] **Step 5:** Commit `src tests` with message "write authorization resources".

### Task 3: Whole-slice checks

- [ ] **Step 1:** `cargo fmt`, then `cargo clippy --all-targets`. Expected: no warnings.
- [ ] **Step 2:** `DATABASE_URL=postgres://postgres:secret@127.0.0.1/laravel cargo test`. Expected: all pass.
- [ ] **Step 3:** Amend `openspec/specs/authz-resources/spec.md` for the rulings: the 404 and 409 messages, the filters and their defaults, `matchingUri` not built, brief against detail form, create 201 with body and `Location`, update and delete 204, the body rules, the scope-by-name creation, the delete rule for permissions, the `attributes`, `permissions` and `scopes` shapes and their 404. Run `npx openspec validate --specs --no-interactive`. Expected: 58 passed.
- [ ] **Step 4:** `cargo run -- route:list`. Expected: 9 more routes, 19 under `/authz/resource-server` in all (2 server, 8 scope, 9 resource).
- [ ] **Step 5:** Commit any formatting or spec change with message "format and specs".
