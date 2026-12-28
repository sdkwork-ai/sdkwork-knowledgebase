# REVIEW-20261228 — Knowledgebase agent profile bindings in TENANT and ORGANIZATION lanes

Status: passed
Owner: SDKWork maintainers
Surface: Knowledgebase App API / Agent profiles and bindings
Owning module: `sdkwork-knowledgebase`

## 1. Symptom

Production `sdkwork-api-cloud-gateway` Docker logs (container
`sdkwork-api-cloud-gateway-production-i1-gateway-1`, image `0.1.293`, window
2026-12-28T09:18:46Z–13:09:58Z) recorded 12 `POST
/app/v3/api/knowledge/agent_profiles/{profileId}/bindings` responses with HTTP
500 (`knowledge_agent_profile_store_failed`):

```text
insert or update on table "kb_agent_knowledge_binding" violates foreign key constraint
"fk_kb_agent_binding_space_scope"
```

All 12 failures came from an ORGANIZATION login (`organization_id =
2904049576270590581`). The caller first created a space, then an agent profile,
then attempted to bind the space to the profile and retried 3 times per profile.

## 2. Root Cause

`KnowledgebaseRuntime` builds `PostgresKnowledgeAgentProfileStore` once with the
deployment-owned runtime organization (`SDKWORK_KNOWLEDGEBASE_ORGANIZATION_ID=1`).
The space store had already been updated to accept a per-request verified
organization lane (`effective_organization_id`; TENANT login = `0`, ORGANIZATION
login = positive claim id), and `rbac`/provider paths were updated in
`REVIEW-20261228-knowledgebase-provider-organization-fallback.md`, but
`HostedAgentService` still used the deployment-bound agent store.

Verified production rows after the failed requests:

- `kb_space`: created in the caller's organization lane =
  `2904049576270590581`.
- `kb_agent_profile`: created in the deployment lane = `1`.
- `kb_agent_knowledge_binding`: no rows (every insert rolled back).

`kb_agent_knowledge_binding` has composite foreign keys
`(tenant_id, organization_id, profile_id)` and
`(tenant_id, organization_id, space_id)`. Binding the profile in lane `1` to a
space in lane `2904049576270590581` therefore violated
`fk_kb_agent_binding_space_scope`.

The same defect affected TENANT logins: profiles and bindings were persisted
in lane `1` instead of the tenant-global lane `0`, and reads/updates/deletes
from another verified scope could not resolve them.

## 3. Fix

- `PostgresKnowledgeAgentProfileStore` now supports
  `with_organization_lane(organization_id)`. Every profile/binding operation
  runs in a transaction with `SELECT set_config('app.current_organization_id',
  <lane>, true)`, matching the space-store RLS lane pattern. Reads, writes and
  the binding foreign keys therefore all bind the verified TENANT (`0`) or
  ORGANIZATION lane.
- `PostgresKnowledgeRetrievalProfileStore` received the same
  `with_organization_lane` support.
- `HostedAgentService` constructs its agent store per request from
  `effective_organization_id(&runtime, &context)`; profile create/retrieve/
  update/delete, binding list/create/update/delete, retrieval preview, and
  agent chat all run in that lane. The chat retrieval-plan resolver and space
  mode resolver also receive the request organization.
- `KnowledgebaseRuntime::get_space_for_authorized_operation_in_organization`
  reads spaces through `get_space_scoped(Some(organization_id), space_id)`, and
  RAG retrieval authorization/mode resolution use the request lane instead of
  the deployment lane.

## 4. Verification

```bash
cargo check -p sdkwork-intelligence-knowledgebase-repository-sqlx -p sdkwork-routes-knowledgebase-app-api
# Finished `dev` profile ... (warnings pre-existing)
node ../sdkwork-specs/tools/check-tenant-isolation-sql.mjs --root .
# tenant isolation SQL standard ok (1 root(s) scanned)
node ../sdkwork-specs/tools/check-api-operation-patterns.mjs --workspace .
# api operation patterns check passed
node ../sdkwork-specs/tools/check-api-response-envelope.mjs --workspace .
# api response envelope check passed
node tools/check_sdkwork_knowledgebase_architecture_alignment.mjs
# Architecture alignment passed
```

Regression coverage added:

- `postgres_optional_integration::postgres_agent_profile_binding_uses_request_organization_lane_when_database_url_configured`
  verifies a pool bound to deployment lane `1` creates a space, profile, and
  binding in TENANT (`0`) and ORGANIZATION (`987654322`) lanes, persists the
  binding in that lane, and does not resolve the profile from the deployment
  lane.
- `integration_tenant_isolation::agent_profile_binding_stays_in_the_verified_organization_lane`
  exercises the HTTP flow for TENANT and ORGANIZATION logins and confirms another
  organization lane gets `404`.

The repository-level PostgreSQL regression above was executed against an
ephemeral local PostgreSQL 18 instance (`sdkwork_ai_test_run_1`):

```text
running 1 test
test postgres_agent_profile_binding_uses_request_organization_lane_when_database_url_configured ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 11 filtered out
```

`cargo check -p sdkwork-routes-knowledgebase-app-api --test integration_tenant_isolation`
finished successfully and compiles the HTTP-level regression test
(`agent_profile_binding_stays_in_the_verified_organization_lane`).
