# OpenSpec Realms and Users Specs Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Write OpenSpec specs for the 80 Realms Admin and Users operations in `openapi.yaml`, as 9 capability specs that pass `openspec validate`.

**Architecture:** Install the OpenSpec CLI as an npm dev dependency, run `openspec init`, then hand-write one `openspec/specs/<capability>/spec.md` per sub-resource. One requirement per operation. A coverage check proves every operation appears in exactly one spec.

**Tech Stack:** `@fission-ai/openspec` (npm, 2.4.2), Markdown, Python 3 (`-I`) for the throwaway coverage check.

**Spec:** `docs/superpowers/specs/2026-12-22-openspec-realms-users-design.md`

## Global Constraints

- Layout: `openspec/specs/<capability>/spec.md`.
- Spec file shape: `# <capability> Specification`, `## Purpose`, `## Requirements`, then `### Requirement: <name>` with a body using SHALL, then `#### Scenario: <name>` with `- **WHEN** ...` / `- **THEN** ...`.
- One requirement per operation, named by what it does (not "GET users").
- First body line of every requirement: the operation in backticks, e.g. `` `GET /admin/realms/{realm}` ``. The coverage check greps for it.
- Scenarios per requirement: success, plus every error status the OpenAPI operation lists (404 unknown realm, 403 forbidden, 409 conflict, 400 bad input). Do not invent statuses OpenAPI does not list.
- Where a requirement reads or writes a table, name the model from `src/models/` (e.g. `realm.rs`, `user_entity.rs`, `credential.rs`).
- Specs only. No Rust, route, handler, or test code.
- Exact status codes, parameters, and body schemas come from `openapi.yaml`; read each operation before writing it.
- Capability names and operation assignment are fixed by the table below.

## Review Focus

- Operations with no listed error response: scenario must still cover 403/404 only if OpenAPI lists them; otherwise state success only. Check no invented statuses.
- Path params with odd shapes: `{user-id}` (hyphen), `{path}` in `group-by-path` (contains slashes), `partialImport` vs `partial-export` (inconsistent casing). Spec uses the exact path from OpenAPI.
- Operations that return 204 vs 200 (DELETE and PUT): THEN line states the exact code.
- Query filters on `GET /users` (`search`, `first`, `max`, `briefRepresentation`, `exact`): need a scenario for paging and for an empty result.
- Secrets: `reset-password` body carries a credential; spec requires the password is never returned or logged.

## Capability map (80 operations)

| Capability | Ops | Paths (under `/admin/realms` unless noted) |
|---|---|---|
| `realms` | 13 | `GET,POST ""`; `GET,PUT,DELETE /{realm}`; `POST /{realm}/logout-all`; `POST /{realm}/partial-export`; `POST /{realm}/partialImport`; `POST /{realm}/push-revocation`; `DELETE /{realm}/sessions/{session}`; `POST /{realm}/testSMTPConnection`; `GET,PUT /{realm}/users-management-permissions` |
| `realm-events` | 6 | `GET,DELETE /{realm}/events`; `GET,DELETE /{realm}/admin-events`; `GET,PUT /{realm}/events/config` |
| `realm-localization` | 7 | `GET /{realm}/localization`; `GET,POST,DELETE /{realm}/localization/{locale}`; `GET,PUT,DELETE /{realm}/localization/{locale}/{key}` |
| `realm-defaults` | 10 | `GET /{realm}/default-groups`; `PUT,DELETE /{realm}/default-groups/{groupId}`; `GET /{realm}/default-default-client-scopes`; `PUT,DELETE .../{clientScopeId}`; `GET /{realm}/default-optional-client-scopes`; `PUT,DELETE .../{clientScopeId}`; `GET /{realm}/group-by-path/{path}` |
| `realm-client-policies` | 9 | `GET,PUT /{realm}/client-policies/policies`; `GET,PUT /{realm}/client-policies/profiles`; `GET,PUT /{realm}/client-types`; `POST /{realm}/client-description-converter`; `GET /{realm}/client-session-stats`; `GET /{realm}/credential-registrators` |
| `users` | 7 | `GET,POST /{realm}/users`; `GET /{realm}/users/count`; `GET,PUT,DELETE /{realm}/users/{user-id}`; `GET /{realm}/users/{user-id}/unmanagedAttributes` |
| `user-profile` | 3 | `GET,PUT /{realm}/users/profile`; `GET /{realm}/users/profile/metadata` |
| `user-credentials` | 11 | `GET .../{user-id}/configured-user-storage-credential-types`; `GET .../credentials`; `DELETE .../credentials/{credentialId}`; `POST .../credentials/{credentialId}/moveAfter/{newPreviousCredentialId}`; `POST .../moveToFirst`; `PUT .../userLabel`; `PUT .../disable-credential-types`; `PUT .../execute-actions-email`; `PUT .../reset-password`; `PUT .../reset-password-email`; `PUT .../send-verify-email` |
| `user-sessions-and-links` | 14 | `GET .../consents`; `DELETE .../consents/{client}`; `GET .../federated-identity`; `GET .../federated-identity-links`; `POST,DELETE .../federated-identity/{provider}`; `GET .../groups`; `GET .../groups/count`; `PUT,DELETE .../groups/{groupId}`; `POST .../impersonation`; `POST .../logout`; `GET .../offline-sessions/{clientUuid}`; `GET .../sessions` |

---

### Task 1: Install and init OpenSpec

**Files:**
- Modify: `package.json`, `package-lock.json`
- Create: `openspec/` (by `openspec init`)

**Interfaces:**
- Produces: `openspec/specs/` directory and a working `npx openspec validate`.

- [ ] **Step 1:** Run `npm i -D @fission-ai/openspec`. Expected: `package.json` devDependencies lists it.
- [ ] **Step 2:** Run `npx openspec --version`. Expected: prints `2.4.2` (or the installed version).
- [ ] **Step 3:** Run `npx openspec init --help`, then `npx openspec init` choosing Claude Code as the tool and the project root as target. Expected: `openspec/` exists. If `init` adds files outside `openspec/` (e.g. `.claude/` commands), keep them and list them in the commit message.
- [ ] **Step 4:** Run `npx openspec validate --help` and note the exact flag to validate all specs (expected `--specs` or `--all`). Use it in every later task.
- [ ] **Step 5:** Commit `package.json package-lock.json openspec` with message "add OpenSpec CLI and init".

### Task 2: `realms` spec (13 ops) — sets the pattern

**Files:**
- Create: `openspec/specs/realms/spec.md`

**Interfaces:**
- Produces: the reference format every later spec copies (Purpose text, requirement naming, scenario phrasing). Backing model: `src/models/realm.rs`.

- [ ] **Step 1:** Read each of the 13 operations in `openapi.yaml` (`grep -n '^  /admin/realms' openapi.yaml`, then read the block). Note listed responses and request body schema names.
- [ ] **Step 2:** Write `spec.md` with `## Purpose` (one sentence: manage realms) and 13 requirements per the Global Constraints. Required requirement names include "List accessible realms", "Import a realm" (scenario: 409 when realm name exists), "Delete a realm", "Log out all sessions of a realm".
- [ ] **Step 3:** Run the validate command from Task 1. Expected: `realms` passes with no errors.
- [ ] **Step 4:** Commit `openspec/specs/realms` with message "spec: realms".

### Task 3: `realm-events` spec (6 ops)

**Files:**
- Create: `openspec/specs/realm-events/spec.md`

**Interfaces:**
- Consumes: format from Task 2. Backing models: `event_entity.rs`, `admin_event_entity.rs`.

- [ ] **Step 1:** Read the 6 operations in `openapi.yaml`. Write `spec.md` in the Task 2 format. `GET events` and `GET admin-events` need scenarios for filters and for an empty result.
- [ ] **Step 2:** Validate. Expected: passes.
- [ ] **Step 3:** Commit "spec: realm-events".

### Task 4: `realm-localization` spec (7 ops)

**Files:**
- Create: `openspec/specs/realm-localization/spec.md`

**Interfaces:**
- Consumes: format from Task 2. No backing model exists; say so in the requirement note ("no model yet").

- [ ] **Step 1:** Read the 7 operations. Write `spec.md`. `POST /localization/{locale}` and `PUT .../{key}` need a 400 scenario only if OpenAPI lists it.
- [ ] **Step 2:** Validate. Expected: passes.
- [ ] **Step 3:** Commit "spec: realm-localization".

### Task 5: `realm-defaults` spec (10 ops)

**Files:**
- Create: `openspec/specs/realm-defaults/spec.md`

**Interfaces:**
- Consumes: format from Task 2. Backing models: `realm.rs`, `keycloak_group.rs`, `client_scope.rs` (table `realm_default_groups` has a migration).

- [ ] **Step 1:** Read the 10 operations. Write `spec.md`. `group-by-path/{path}` needs a scenario with a nested path (`/a/b`) and a 404 for a missing group.
- [ ] **Step 2:** Validate. Expected: passes.
- [ ] **Step 3:** Commit "spec: realm-defaults".

### Task 6: `realm-client-policies` spec (9 ops)

**Files:**
- Create: `openspec/specs/realm-client-policies/spec.md`

**Interfaces:**
- Consumes: format from Task 2. Backing models: `client.rs`, `client_session.rs`, `component.rs` where relevant.

- [ ] **Step 1:** Read the 9 operations. Write `spec.md`. `client-description-converter` scenario: bad input returns the status OpenAPI lists.
- [ ] **Step 2:** Validate. Expected: passes.
- [ ] **Step 3:** Commit "spec: realm-client-policies".

### Task 7: `users` spec (7 ops)

**Files:**
- Create: `openspec/specs/users/spec.md`

**Interfaces:**
- Consumes: format from Task 2. Backing models: `user_entity.rs`, `user_attribute.rs`.

- [ ] **Step 1:** Read the 7 operations. Write `spec.md`. `POST users` needs a 409 scenario for duplicate username or email. `GET users` needs the paging and empty-result scenarios from Review Focus.
- [ ] **Step 2:** Validate. Expected: passes.
- [ ] **Step 3:** Commit "spec: users".

### Task 8: `user-profile` spec (3 ops)

**Files:**
- Create: `openspec/specs/user-profile/spec.md`

**Interfaces:**
- Consumes: format from Task 2.

- [ ] **Step 1:** Read the 3 operations. Write `spec.md`.
- [ ] **Step 2:** Validate. Expected: passes.
- [ ] **Step 3:** Commit "spec: user-profile".

### Task 9: `user-credentials` spec (11 ops)

**Files:**
- Create: `openspec/specs/user-credentials/spec.md`

**Interfaces:**
- Consumes: format from Task 2. Backing model: `credential.rs`.

- [ ] **Step 1:** Read the 11 operations. Write `spec.md`. `reset-password` requirement: password never returned or logged (Review Focus). `moveAfter` and `moveToFirst` scenarios cover credential order changes.
- [ ] **Step 2:** Validate. Expected: passes.
- [ ] **Step 3:** Commit "spec: user-credentials".

### Task 10: `user-sessions-and-links` spec (14 ops)

**Files:**
- Create: `openspec/specs/user-sessions-and-links/spec.md`

**Interfaces:**
- Consumes: format from Task 2. Backing models: `user_session.rs`, `user_consent.rs`, `federated_user.rs`, `keycloak_group.rs`.

- [ ] **Step 1:** Read the 14 operations. Write `spec.md`. `impersonation` requirement: needs a permission scenario (403 without it).
- [ ] **Step 2:** Validate. Expected: passes.
- [ ] **Step 3:** Commit "spec: user-sessions-and-links".

### Task 11: Coverage check across all specs

**Files:**
- Create (scratchpad, not in repo): `/tmp/claude-1000/s/128774417128/scratchpad/coverage.py`

**Interfaces:**
- Consumes: all 9 `spec.md` files and `openapi.yaml`.

- [ ] **Step 1:** Write `coverage.py`: load `openapi.yaml`, collect `METHOD path` for every operation tagged `Realms Admin` or `Users`; read every `openspec/specs/*/spec.md`; collect backticked `METHOD path` lines. Print operations missing from specs, operations in specs not in OpenAPI, and operations present in more than one spec.
- [ ] **Step 2:** Run `python3 -I coverage.py` from the repo root. Expected: 80 covered, 0 missing, 0 extra, 0 duplicate. Fix specs until true.
- [ ] **Step 3:** Run the validate-all command. Expected: 9 specs pass.
- [ ] **Step 4:** Commit any fixes with message "spec: fix coverage gaps".
