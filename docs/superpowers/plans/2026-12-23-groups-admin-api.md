# Groups Admin API Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The group hierarchy of a realm: list, count, create, get, update, delete groups, and list and add subgroups.

**Architecture:** Thin handlers in `src/http/handlers/groups.rs` and `group_children.rs`. Logic in `src/actions/groups/` (`tree.rs`: load a realm's groups once and answer path, parent, children, descendants in memory; `representation.rs`: JSON ↔ `keycloak_group` + `group_attribute`, validation; `lifecycle.rs`: create, update, move, delete). Same patterns as slices 2 to 4, including `http::admin_body::raw_json`.

**Tech Stack:** Laravel for Rust 0.4 (Postgres), `serde_json`. No new crates.

**Spec:** `openspec/specs/groups/spec.md` (List, Create, Count, Get, Update, Delete) and `openspec/specs/group-subgroups-and-members/spec.md` (List subgroups, Add a subgroup only). Conventions: `docs/superpowers/plans/2026-12-23-clients-admin-api.md`.

## Scope

In: `GET|POST /admin/realms/{realm}/groups`, `GET /groups/count`, `GET|PUT|DELETE /groups/{group-id}`, `GET|POST /groups/{group-id}/children`.

Out (later slices): group `management/permissions`, `members`, group role mappings (realm and client), user group membership, default groups. Writes ignore `realmRoles`, `clientRoles`, `access`, `subGroups`, `path`, `subGroupCount`.

## Global Constraints

- Rules from slices 2 to 4 hold: `{realm}` is the realm name; errors are `{"errorMessage": "..."}` through `admin_error`; unknown realm 404 `Realm not found.`; values the database cannot hold (over 255 characters, NUL) give 400, never 500; bodies are read with `raw_json`; a NUL in a path segment or filter is 404 or 400, never 500. Tests run with `DATABASE_URL=postgres://postgres:secret@127.0.0.1/laravel cargo test`.
- `{group-id}` is the group's `id` (UUID string). A group of another realm is 404 `Group not found.` on every route.
- Top-level groups have `parent_group = " "` (a single space, Keycloak's convention). Group names are unique among siblings (unique index `sibling_names` on `(realm_id, parent_group, name)`), case-sensitive. A taken name gives 409; use `db::is_unique_violation` for the race.
- Name: required on create, trimmed, 1 to 255 characters, no control characters. Update: `name` present must be valid; absent keeps the name.
- Representation: `id`, `name`, `path` (`/parent/child`, names joined; a `/` inside a name is escaped as `~/`), `parentId` (omitted for top-level), `subGroupCount`, `attributes` (name → array of strings, from `group_attribute`), `subGroups` (array, see below). `realmRoles`, `clientRoles`, `access` are omitted. `attributes` values may be strings, numbers or booleans in a request, stored as strings (1 to 255 characters; names 1 to 255); present on write replaces the whole map, absent leaves it alone.
- Success codes: list 200, count 200 (`{"count": n}`), create 201 with `Location: {APP_URL}/admin/realms/{realm}/groups/{id}` and empty body, get 200, update 204, delete 204; children list 200, add child 201 with `Location` ending in `/groups/{id}` or 204 when an existing group moved.
- List `GET /groups`: with no filter, the top-level groups, ordered by name; `first` and `max` page them (defaults 0 and 100, cap 1000, bad values fall back as for clients). `search` (case-insensitive contains on name) or `exact=true` (equality) returns matching groups of any depth as a flat list. `q=key:value` pairs (space separated, ANDed, exact on attributes; a malformed pair is 400) filter the same way. `briefRepresentation` (default true) returns `id`, `name`, `path`, `subGroupCount` only; false adds `attributes`. `populateHierarchy` (default true) nests `subGroups` recursively for top-level results without a filter; false or any filter leaves `subGroups` out. `subGroupsCount=false` omits `subGroupCount`.
- Count `GET /groups/count`: `{"count": n}` of all groups of the realm; `top=true` counts top-level only; `search` filters by name contains.
- Create `POST /groups`: body without `id` creates a top-level group. A body with an `id` that names an existing group of the realm moves that group to the top level and returns 204 (409 if a top-level sibling has its name); an unknown `id` is 404 `Group not found.`.
- Children: `GET /groups/{id}/children` lists direct children ordered by name, paged, with `search`/`exact`, `briefRepresentation` (default true) and `subGroupsCount` as above. `POST /groups/{id}/children` creates a child, or moves the group named by body `id` under this one. A move into the group itself or one of its own descendants is 400 `A group cannot be moved into itself or its descendants.`
- Update never changes the parent. Subgroups in the body are ignored.
- Delete removes the group, every descendant, and their rows: attributes, role mappings (foreign keys via `purge`), plus `user_group_membership`, `fed_user_group_membership` and `realm_default_groups` rows (no foreign key; add them to `LOGICAL_REFERENCES` in `src/actions/realms/lifecycle.rs`). `purge` stops at self-references, so collect descendants in code and purge each id.
- Rust style, handlers and tests follow `AGENTS.md`.

## Review Focus

- A group of another realm through this realm's path (get, update, delete, children list and add, move by body `id`) is 404 and nothing changes. Test: `a_group_of_another_realm_is_not_reachable`.
- Sibling name conflicts: same name twice at one level 409 on create, update, add child and move; the same name under different parents is fine; a group keeps its own name on update. Test: `names_are_unique_among_siblings`.
- Moving a group into itself or its own descendant is 400 and changes nothing; a deep chain is not a stack overflow or 500. Test: `a_group_cannot_move_into_its_own_subtree`.
- Delete removes descendants at every depth, memberships, role mappings, attributes, and nothing of siblings. Test: `deleting_a_group_removes_the_subtree_and_its_rows` (whole-database snapshot).
- List filters with `%`, `_`, `'`, NUL never 500; paging bounded. Tests: `filters_treat_wildcards_as_text`, `paging_values_are_bounded` (assert the cap with enough rows, not `<= n`).
- `path` for names containing `/` and for deep trees is right; no N+1 queries per group in list (load the tree and attributes in one query each). Test: `paths_escape_slashes`.

---

### Task 1: Tree, representation, get

**Files:**
- Create: `src/actions/groups/mod.rs`, `tree.rs`, `representation.rs`, `lookup.rs`, `src/http/handlers/groups.rs`, `tests/groups.rs`
- Modify: `src/actions/mod.rs`, `src/http/handlers/mod.rs`, `src/routes/keycloak.rs`

**Interfaces:**
- Produces: `lookup::group_in_realm(realm_id: &str, group_id: &str) -> Result<Option<KeycloakGroup>>` (`None` for NUL); `tree::Tree::load(realm_id: &str) -> Result<Tree>` with `path(&self, id) -> String`, `children(&self, parent: &str) -> Vec<&KeycloakGroup>` (ordered by name), `descendants(&self, id) -> Vec<String>`, `is_descendant(&self, ancestor: &str, id: &str) -> bool` (iterative, no recursion); `representation::group_json(group, tree, attrs, options) -> Value` and `attributes_for(ids: &[String]) -> Result<HashMap<String, Map<String, Value>>>`; handler `groups::show`.
- [ ] **Step 1: Write failing tests**: `reading_a_group_requires_a_token`, `an_admin_gets_a_group` (all keys, `parentId` for a child, `subGroupCount`, attributes), `an_unknown_group_or_realm_is_a_404`, `a_group_of_another_realm_is_not_reachable` (GET half), `paths_escape_slashes`.
- [ ] **Step 2:** Run `cargo test --test groups`. Expected: FAIL.
- [ ] **Step 3:** Implement; route `GET /realms/{realm}/groups/{group-id}`.
- [ ] **Step 4:** Run `cargo test --test groups`. Expected: PASS.
- [ ] **Step 5:** Commit `src tests` with message "get groups".

### Task 2: List and count

**Files:** Create `src/actions/groups/search.rs`; modify `groups.rs`, routes, `tests/groups.rs`.
**Interfaces:** Produces `search::GroupFilter { search: Option<String>, exact: bool, q: Option<String> }`, `search::find(realm_id, &GroupFilter, first, max) -> Result<Result<Vec<KeycloakGroup>, String>>` for flat filtered results, `count(realm_id, top: bool, search: Option<&str>) -> Result<Result<u64, String>>`; handlers `groups::index`, `groups::count` (register `/groups/count` before `/groups/{group-id}`).
- [ ] **Step 1: Write failing tests**: `listing_and_counting_groups_require_a_token`, `an_admin_lists_top_level_groups` (ordered, other realm excluded, nested `subGroups` when `populateHierarchy` is true, absent when false), `brief_and_full_representations`, `search_exact_and_q_filters` (any depth, flat), `an_unparsable_q_pair_is_a_400`, `filters_treat_wildcards_as_text` (incl. NUL 400), `paging_values_are_bounded` (6 groups with `max=2`, plus bad values), `count_matches_the_list` (`top=true`, `search`).
- [ ] **Step 2:** Run. Expected: new tests FAIL.
- [ ] **Step 3:** Implement with `db::table("keycloak_group")` and bound filters; one attribute query for the page.
- [ ] **Step 4:** Run `cargo test --test groups`. Expected: PASS.
- [ ] **Step 5:** Commit `src tests` with message "list and count groups".

### Task 3: Create and children

**Files:** Create `src/actions/groups/lifecycle.rs`, `src/http/handlers/group_children.rs`; modify `representation.rs` (`validate`), `groups.rs`, routes, `tests/groups.rs`.
**Interfaces:** Produces `lifecycle::GroupOutcome { Created(String), Moved, NameUsed, NotFound, Cycle }`, `create_group(realm: &Realm, parent: Option<&KeycloakGroup>, body: &Map<String, Value>) -> Result<GroupOutcome>` (a body `id` means move), handlers `groups::store`, `group_children::index`, `group_children::store`.
- [ ] **Step 1: Write failing tests**: `creating_a_group_requires_a_token`, `an_admin_creates_a_group` (201, Location, attributes, nested ignored keys), `names_are_unique_among_siblings` (create and add-child halves), `invalid_bodies_are_rejected`, `an_admin_adds_and_lists_children` (direct children only, filters, paging, brief), `an_existing_group_is_moved_by_id` (top level and under a parent, 204), `a_group_cannot_move_into_its_own_subtree`, `a_group_of_another_realm_is_not_reachable` (children list, add, move halves), `creating_a_group_in_an_unknown_realm_is_a_404`.
- [ ] **Step 2:** Run. Expected: new tests FAIL.
- [ ] **Step 3:** Implement; the move checks the cycle with `Tree::is_descendant` before writing; pre-check the name, then re-check after a unique violation. Attributes and the group row in one transaction.
- [ ] **Step 4:** Run `cargo test --test groups`. Expected: PASS.
- [ ] **Step 5:** Commit `src tests` with message "create groups and subgroups".

### Task 4: Update

**Files:** Modify `lifecycle.rs`, `groups.rs`, routes, `tests/groups.rs`.
**Interfaces:** Produces `lifecycle::update_group(group: &KeycloakGroup, body: &Map<String, Value>) -> Result<GroupOutcome>`; handler `groups::update`.
- [ ] **Step 1: Write failing tests**: `updating_a_group_requires_a_token`, `an_admin_updates_a_group` (name, attributes replace, absent keeps, parent unchanged, `subGroups` and `id` in body ignored), `names_are_unique_among_siblings` (update half, own name allowed), `invalid_update_bodies_are_rejected`, `updating_a_group_of_another_realm_or_an_unknown_group_is_a_404`.
- [ ] **Step 2:** Run. Expected: new tests FAIL.
- [ ] **Step 3:** Implement in one transaction.
- [ ] **Step 4:** Run `cargo test --test groups`. Expected: PASS.
- [ ] **Step 5:** Commit `src tests` with message "update groups".

### Task 5: Delete

**Files:** Modify `lifecycle.rs`, `src/actions/realms/lifecycle.rs` (`LOGICAL_REFERENCES`: `user_group_membership.group_id`, `fed_user_group_membership.group_id`, `realm_default_groups.group_id`, each → `keycloak_group.id`), `groups.rs`, routes, `tests/groups.rs`.
**Interfaces:** Produces `lifecycle::delete_group(realm_id: &str, group_id: &str) -> Result<()>`; handler `groups::destroy`.
- [ ] **Step 1: Write failing tests**: `deleting_a_group_requires_a_token`, `deleting_a_group_removes_the_subtree_and_its_rows` (three levels, attributes, role mappings, user memberships; keeper tree; whole-database snapshot), `deleting_a_group_of_another_realm_or_an_unknown_group_is_a_404`, `deleting_a_realm_still_works_with_groups` (realm delete with a tree).
- [ ] **Step 2:** Run. Expected: new tests FAIL.
- [ ] **Step 3:** Implement: descendants from `Tree`, deepest first, `purge("keycloak_group", "id", id)` each, in one transaction.
- [ ] **Step 4:** Run `cargo test`. Expected: PASS.
- [ ] **Step 5:** Commit `src tests` with message "delete groups".

### Task 6: Whole-slice checks

- [ ] **Step 1:** `cargo fmt`, then `cargo clippy --all-targets`. Expected: no warnings.
- [ ] **Step 2:** `DATABASE_URL=postgres://postgres:secret@127.0.0.1/laravel cargo test`. Expected: all pass.
- [ ] **Step 3:** Amend `openspec/specs/groups/spec.md` and `group-subgroups-and-members/spec.md` for rulings made here (404 for another realm's group, 400 and 409 scenarios, cycle rule, filters). Run `npx openspec validate --specs --no-interactive`. Expected: 58 passed.
- [ ] **Step 4:** Run the coverage check (417 operations). Expected: 417 present, 0 missing, 0 duplicate, extras only `GET /admin/whoami` and the token endpoint.
- [ ] **Step 5:** `cargo run -- route:list`. Expected: the 8 group routes under the `/admin` group.
- [ ] **Step 6:** Commit any formatting or spec change with message "format and specs".
