# REVIEW-20261221 — Knowledge space tenant/organization login scope

Status: passed
Owner: SDKWork knowledgebase maintainers
Scope: `knowledge.spaces.list`, `knowledge.spaces.create`, space member reads,
and the `/knowledge-bases` console capabilities they back

## Summary

- `TENANT` sessions resolve to `organization_id=0`; `ORGANIZATION` sessions
  resolve to the positive organization carried by the verified credential.
  Neither lane falls back to the deployment-bound organization.
- Space list/create/member reads continue to bind the resolved organization on
  the store operation. The authenticated backend operator remains the creator.
- Team spaces require an organization owner. Creating or reclassifying to the
  `team` scope from a `TENANT` session fails closed with HTTP 403 and platform
  code `40304` (`organization_context_required`), instead of emitting a generic
  validation error or writing a tenant-global team row.
- The tenant/organization integration fixtures now assert that a verified
  positive organization succeeds even when a different runtime organization is
  configured, and that tenant team-space creation is rejected with `40304`.
- The backend OpenAPI route gate now understands `PUT`, restoring the full
  operation-path mount assertion.

## Verification

- `cargo test -p sdkwork-routes-knowledgebase-backend-api` — 40 passed.
- `cargo test -p sdkwork-routes-knowledgebase-app-api --lib hosted_access::tests` — 7 passed.
- `cargo test -p sdkwork-routes-knowledgebase-app-api --test integration_tenant_isolation --no-run` — compiled.
- `node ../sdkwork-specs/tools/check-tenant-isolation-sql.mjs --root .` — passed.
- `node ../sdkwork-specs/tools/check-api-operation-patterns.mjs --workspace .` — passed.

The PostgreSQL-backed tests in `integration_tenant_isolation.rs` remain ignored
without a database URL and were compiled but not executed.
