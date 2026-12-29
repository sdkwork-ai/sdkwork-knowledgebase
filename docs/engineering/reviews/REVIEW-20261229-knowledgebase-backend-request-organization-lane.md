# REVIEW-20261229 — Knowledgebase backend request organization lane

Status: passed
Owner: SDKWork maintainers
Surface: Knowledgebase Backend API
Owning module: `sdkwork-knowledgebase`

## 1. Symptom

Production `sdkwork-api-cloud-gateway` Docker logs (`api.birdcoder.com`,
container `sdkwork-api-cloud-gateway-production-i1-gateway-1`, image
`0.1.298`) still returned HTTP 403 / platform code `40304` for:

- `GET /backend/v3/api/knowledge/provider_default`
- `GET /backend/v3/api/knowledge/provider_catalog`

with:

```json
{
  "title": "Forbidden",
  "status": 403,
  "detail": "authenticated organization does not match configured runtime organization",
  "code": 40304
}
```

All other production 4xx/5xx in the same Docker log window were unrelated
(401 open-api probes, 404 update/verify config, 422 supplier recharge
configuration, 429 app access token rate limits); no other knowledgebase
endpoint appeared.

## 2. Root Cause

The source fix from
`REVIEW-20261228-knowledgebase-provider-organization-fallback.md` was committed
after the running production image was built (`0.1.298` carries knowledgebase
head `9cda739`; the Provider lane fix is in the later `680bb68` sync). In
addition, the remaining backend admin routes still shared the same
deployment-organization gate (`require_backend_context` called
`ensure_runtime_organization`) and runtime-bound stores, so organization logins
would keep hitting `40304` or read the deployment lane on those routes after
the Provider routes were fixed.

## 3. Fix

- Backend admin routes now authorize against the verified runtime tenant and
  permission scope only; the verified credential organization is the request
  data lane (`TENANT` = `0`, `ORGANIZATION` = its positive organization id).
  Deployment runtime organization is never compared with the request scope.
- Provider migration administration intentionally stays bound to the deployment
  organization (`require_backend_migration_context` /
  `require_backend_migration_mutation_context`): its background worker runs in
  that deployment runtime organization.
- `KnowledgeBackendApi::scoped_for_organization` returns a request-scoped API;
  `BackendState::for_organization` swaps in that API before the handler runs.
- `KnowledgebaseRuntime::scoped_for_organization` clones the runtime with
  organization-owned stores bound to the verified lane and rebuilds the
  knowledge-engine registry against those lane stores.
- Organization-owned repository stores gained `with_organization_lane` setters.
- Added router regressions: admin routes accept a verified organization outside
  the runtime lane and invoke `scoped_for_organization` with that organization;
  deployment-bound Provider migration administration still rejects a mismatched
  organization.

## 4. Verification

- `cargo check -p sdkwork-routes-knowledgebase-backend-api -p sdkwork-routes-knowledgebase-app-api` — passed (`Finished dev profile`, pre-existing workspace/unused warnings only).
- `cargo test -p sdkwork-routes-knowledgebase-backend-api --test backend_web_framework_routes` — 17 passed, 2 failed. Both failures are the pre-existing personal-login JWT middleware tests documented in `REVIEW-20261228-knowledgebase-provider-organization-fallback.md` (`401` before handler / before permission assertion); the new and updated organization-lane tests pass.
- `node ../sdkwork-specs/tools/check-tenant-isolation-sql.mjs --root .` — passed.
- `node ../sdkwork-specs/tools/check-api-operation-patterns.mjs --workspace .` — passed.

## 5. Production Release Note

Production is still running gateway image `0.1.298`, built from knowledgebase
head `9cda739` before the Provider organization-lane fix and this follow-up.
The deployed bundle must be rebuilt from a commit containing this change and
rolled out before either endpoint stops returning `40304`.
