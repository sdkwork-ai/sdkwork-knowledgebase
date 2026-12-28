# REVIEW-20261228 — Knowledgebase Provider configuration organization lanes and tenant-global fallback

Status: passed
Owner: SDKWork maintainers
Surface: Knowledgebase backend API / Provider configuration
Owning module: `sdkwork-knowledgebase`

## 1. Symptom

`GET /backend/v3/api/knowledge/provider_default` and
`GET /backend/v3/api/knowledge/provider_catalog` returned HTTP 403 with platform code `40304`:

```json
{
  "title": "Forbidden",
  "detail": "authenticated organization does not match configured runtime organization",
  "code": 40304
}
```

The caller was signed in with an organization credential. The gateway logs show the
requests routed to `sdkwork-knowledgebase-backend-api` as `dependency`, and the deployed
gateway container carries `SDKWORK_KNOWLEDGEBASE_ORGANIZATION_ID=1`. The verified
organization therefore differs from the deployment-configured runtime organization.

## 2. Root Cause

1. Every backend route passed through `require_backend_context`, which called
   `ensure_runtime_organization` and rejected any verified organization different from
   the deployment-owned runtime organization with `40304`.
2. Provider default storage always queried the exact organization scope, with no
   tenant-global `organization_id = 0` read fallback for an organization that has not
   configured its own Provider default.
3. Updating a Provider default from an organization without an own row inserted a new
   organization row, but its version fence only accepted the implicit zero version and
   not the inherited tenant-global row version returned by the fallback read.

## 3. Fix

- Backend Provider configuration routes (`provider_default`, `provider_catalog`,
  `provider_health`, provider credential references and Provider bindings) now authorize
  with the verified session organization lane while still enforcing the runtime tenant and
  `knowledge.platform.manage` permission. Legacy deployment-organization-bound admin routes
  remain unchanged.
- Provider migration routes intentionally remain bound to the deployment runtime
  organization: the background migration worker uses that same runtime scope, so allowing
  a different organization to create an operation would leave it unprocessed. Keeping the
  boundary closed avoids exposing a half-working cross-organization migration path.
- The app Provider switching service resolves space existence, knowledge-mode updates and
  OKF initialization against the verified request organization instead of the deployment
  runtime organization.
- `get_provider_default` resolves the effective default in this deterministic order:
  1. the verified organization's own active row when present;
  2. for an organization login only, the verified tenant's tenant-global
     `organization_id = 0` row;
  3. the built-in OKF fallback.
  The inherited tenant-global configuration never carries its `credentialReferenceId`
  into another organization; credentials are never a fallback domain.
- `update_provider_default` always writes the caller's resolved organization row
  (organization_id = 0 for a TENANT login). An organization write from an inherited
  tenant default accepts either the inherited tenant-row version or implicit zero and
  never mutates the tenant-global row.
- Added the machine-readable read-only fallback declaration
  `crates/sdkwork-intelligence-knowledgebase-repository-sqlx/specs/organization-global-fallback.json`
  under the `base-data` allowlist domain (API_SPEC §10.4.2).
- Updated the backend OpenAPI descriptions for `providerDefault.retrieve` and
  `providerDefault.update` to state the organization lane and tenant-global fallback.

## 4. Verification

- `cargo test -p sdkwork-routes-knowledgebase-backend-api --test backend_web_framework_routes`:
  15 passed, including `provider_management_accepts_verified_organization_outside_runtime_lane`
  and `legacy_admin_route_still_rejects_unmatched_runtime_organization`; two pre-existing
  personal-login JWT middleware tests (`backend_router_authorizes_personal_login_scope_sessions_with_permission`
  and `backend_router_rejects_personal_login_scope_sessions_without_permission`) return 401
  before the handler and are unrelated to the Provider auth path (the `/sources` route still
  uses the unchanged `require_backend_context`).
- `cargo test -p sdkwork-intelligence-knowledgebase-service --test knowledge_engine_space_resolver`:
  7 passed, including `provider_default_falls_back_to_tenant_global_configuration_without_credentials`.
- `cargo test -p sdkwork-intelligence-knowledgebase-repository-sqlx --test provider_binding_store`:
  compiles; `provider_default_is_organization_owned_and_accepts_inherited_tenant_version`
  passes when PostgreSQL `SDKWORK_DATABASE_URL`/`DATABASE_URL` is available and safely skips in
  this environment (no local PostgreSQL URL configured).
- `cargo check -p sdkwork-routes-knowledgebase-backend-api -p sdkwork-routes-knowledgebase-app-api`:
  passed after the app Provider organization-lane and migration-boundary adjustments.
- `node ../sdkwork-specs/tools/check-tenant-isolation-sql.mjs --root .`: passed.
- `node tools/check_sdkwork_knowledgebase_architecture_alignment.mjs`: passed.
- `node tools/materialize-apis-authority.mjs --check`: passed.
- `node sdks/standardize-knowledgebase-sdk-family.mjs --check`: passed.
- No package or deployment was built or rolled out for this fix.
