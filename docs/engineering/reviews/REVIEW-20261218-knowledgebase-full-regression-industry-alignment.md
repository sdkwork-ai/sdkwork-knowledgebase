# REVIEW-20261218 — Knowledgebase 前后端完整性与行业能力对齐

Status: 核心功能回归通过；行业能力评估列出已支持项与待补齐项。
Owner: SDKWork maintainers
Application: sdkwork-knowledgebase
Scope: Rust backend (`crates/`), PC React frontend (`apps/sdkwork-knowledgebase-pc`),
mock/browser E2E, API/SDK contracts, provider management and CloudRouter integration.

## 1. Regression Summary

| Area | Command | Result |
| --- | --- | --- |
| PC frontend tests | `pnpm test:frontend` | 7 packages passed; 339 tests initially, **342** after adding 3 provider-settings tests |
| PC TypeScript | `pnpm --dir apps/sdkwork-knowledgebase-pc exec tsc --noEmit` | **0 errors** (8 pre-existing errors fixed) |
| Knowledgebase service (full crate) | `cargo test -p sdkwork-intelligence-knowledgebase-service` | 27 suites, **334 passed**, 0 failed |
| Observability crate | `cargo test -p sdkwork-knowledgebase-observability` | **21 passed** (includes OTLP endpoint tests); `--features otel` check passes |
| Security gates | `pnpm test:security` | **36 + 4 passed** |
| Phase-2 readiness | `pnpm test:phase2-readiness` | passed |
| Smoke | `pnpm test:smoke` | passed |
| Node E2E bootstrap | `pnpm test:e2e` | passed |
| Playwright mock E2E | `cd apps/sdkwork-knowledgebase-pc && pnpm exec playwright test` | **11 passed** (Chromium, production-shaped bundle, mocked App API) |
| Topology / observability / launch / domain gates | `pnpm test:topology`, `test:observability`, `test:launch-readiness`, `test:web-domain-routing-standard` | all passed |
| App composition / layering | `pnpm check:app-composition` | passed |
| App SDK drift/check | `node tools/knowledgebase_sdk_generate.mjs --check --family sdkwork-knowledgebase-app-sdk` | passed |
| API contract materialization | `pnpm api:materialize:check` | passed |
| App SDK TypeScript publish check | `node bin/publish-core.mjs --language typescript --action check` | passed |

New in this round:

- PC knowledge-space settings now has a **Knowledge Engine** tab
  (`KnowledgeBaseSettingsModal.tsx`) that lists `providerCatalog`, shows the
  space's tested `health` + `search` bindings, and calls
  `spaces.provider.update` through the generated App SDK.
- New service `knowledgeSpaceProviderService.ts` with 3 Vitest cases
  (catalog/binding loading, provider switch forwarding, tested-binding
  selection ordering).

## 2. Capability Matrix

Legend: ✅ supported and covered by tests/contracts; ◐ partial or
configuration-dependent; ✘ not implemented (documented gap).

| Capability | Status | Evidence / notes |
| --- | --- | --- |
| Multi-space knowledge bases | ✅ | spaces APIs (app/backend/open), Drive-backed space ACL, tenant/organization RLS |
| Roles & sharing | ✅ | Owner/Writer/Reader grants; public share (permission + guest link); Wiki publication controls |
| Tenant/organization isolation | ✅ | RLS + organization-lane store calls; tenant identity standard tests pass |
| Markdown/plain ingestion | ✅ | `ingests.create`, `ApiMarkdownIngestPipeline`; 4 pipeline tests + full service suite |
| Drive / Git import and sync | ✅ | `driveImports.create`, `gitImports.create`, `gitSyncs.create`; Drive-first storage |
| Web link fetch & WeChat ingestion | ✅ | bounded HTTP fetch with redaction tests; WeChat article/official-account routes |
| PDF / DOCX / PPTX / XLSX extraction | ✅ | `sdkwork-knowledgebase-document-extraction` text extraction |
| OCR / scanned PDF / images / audio / video | ✘ | typed failure for scanned/encrypted PDF; no OCR/media transcription pipeline |
| Markdown-aware chunking | ✅ | `split_markdown_chunks`, bounded 8,192 chars/chunk and 1,024 chunks per ingest |
| User-selectable semantic / parent-child chunking | ✘ | chunking is markdown-paragraph based; no per-space strategy configuration |
| Embeddings | ✅ | CloudRouter embedding client (`openai/text-embedding-3-small` by default), durable backlog, embeddings store; new 4-test pipeline |
| Vector + keyword + hybrid retrieval | ✅ | pgvector layered backend, PostgreSQL keyword fallback, hybrid merge; 6 retrieval tests |
| Multi-space retrieval & filters | ✅ | `bindings[]` with priority/topK/minScore, source/document filters |
| Rerank | ◐ | retrieval profile persists `rerank_enabled`, but the retrieval service does not execute a reranker |
| Query rewrite / expansion | ✘ | no rewrite stage in the retrieval service |
| Citations, context packs, traces | ✅ | context budget, citation assembly, persisted retrieval trace/hit rows; tests pass |
| Retrieval evaluation | ✅ | retrieval evaluation tool + quality evidence tests (9 passed); production evidence still pending |
| Native engines | ✅ | native OKF bundle + native RAG registry and tests (12 engine tests) |
| Third-party provider abstraction | ✅ | 16 catalog vendors, 14 executable adapters + 2 catalog-only frameworks; 14 provider contract certifications |
| Default provider | ✅ | tenant/org default; new spaces inherit its knowledge mode when mode is omitted |
| Space provider switching | ✅ | App/Open/Backend APIs; external target requires a tested health/search binding; App path requires space Owner |
| Provider administration | ✅ | CloudRouter storage center knowledge group + shared Provider admin workspace (credentials, bindings, tests, activation, migration/rollback) |
| Document lifecycle | ✅ | document CRUD, content list, version list/create, visibility, soft delete |
| OKF bundle / Wiki publication | ✅ | OKF imports/exports/lint/candidate workflows; Wiki publication and source visibility |
| Agent profiles & knowledge bindings | ✅ | CRUD, retrieval preview, chat preview; 4 agent-service tests + 4 agent-route tests |
| Agent Kernel integration | ✅ | `sdkwork-knowledgebase-agent-provider` 38 tests (OKF/RAG/external modes, citations, error mapping) |
| Other agent runtimes | ✅ | `sdkwork-agents-knowledgebase-bridge` 7 tests (in-process + HTTP, generated App Rust SDK, dual-token forwarding) |
| MCP | ✅ | 6 tools (`spaces.list`, `documents.list/read/ingest`, `search`, `context_pack`), 14 tests |
| Public Open API | ✅ | 16 operations: spaces, documents, versions, content, ingest, retrieve, context pack, browser, provider catalog/bindings/update, MCP |
| App API | ✅ | 79 operations (includes provider catalog/bindings/switch) |
| Backend admin API | ✅ | 56 operations; fine-grained `spaces.read`/`spaces.write` tiers plus `knowledge.platform.manage` |
| Audit / observability | ✅ | audit-event persistence, auth failure/billing/embedding metrics, trace IDs on ProblemDetails; production OTLP endpoint in topology is missing (pre-existing config drift) |
| Admin console frontend | ✅ | space management, members, settings, model settings, new engine-provider tab, Open API panel, WeChat/OA panels |
| Industry multimodal ingestion | ✘ | no image/audio/video understanding or OCR inside the knowledgebase |

## 3. Frontend Provider Settings

`KnowledgeBaseSettingsModal` gained a **Knowledge Engine** tab:

- Loads the provider catalog and the current space's provider bindings through
  `knowledgeSpaceProviderService` (generated App SDK only, no raw HTTP).
- Lets a space owner choose a native engine (OKF / RAG) or a third-party
  implementation; for external implementations it shows only bindings that are
  in `testing`/`active` lifecycle state and expose `health` + `search`
  capabilities, with the active binding sorted first.
- Submits `implementationId`, `bindingId` and `expectedBindingVersion` to
  `spaces.provider.update`, then refreshes bindings and shows the switched
  provider name.
- Error states are localized (zh-CN / en-US) and announced via `role="alert"`;
  success via `role="status"`.
- Requires no platform permission; the server enforces space Owner ACL.

## 4. Backend Regression Fixes

- `verify-knowledgebase-security.test.mjs` assertions updated to the current
  security model:
  - organization-scope sessions are isolated through their resolved enterprise
    lane (`effective_organization_id`) instead of a hard runtime-organization
    match;
  - backend OpenAPI declares `knowledge.spaces.read` for `spaces.list` and
    `spaces.members.list`, `knowledge.spaces.write` for `spaces.create`, and
    `knowledge.platform.manage` for all other operations.
- `verify-knowledgebase-topology.test.mjs` now accepts the explicit
  `wrap_router_with_web_framework_from_env` wrapping used by
  `served_router_with_pool` for in-process Agents grounding.
- Regenerated the App TypeScript SDK so its Provider operations
  (`providerCatalog`, `spaces.providerBindings`, `spaces.provider`) are present
  and match the OpenAPI contract; `api:materialize:check` and the SDK drift
  check pass.

## 5. Mock / E2E Coverage

- Node mock E2E scripts: `pnpm test:e2e` (bootstrap verification) passed.
- Playwright specs under `apps/sdkwork-knowledgebase-pc/e2e` use
  `knowledgeApiMocks.ts` with a mocked App API for notes, search, authoring,
  agent writing and the authenticated shell (**11 tests, Chromium, all pass**).
  The previous production-bundle boot failure
  (`Cannot read properties of undefined (reading 'empty')`) was a chunk-split
  cycle in the editor stack: Rolldown `advancedChunks` kept the ProseMirror /
  Tiptap modules inside feature groups and then split that group by `maxSize`,
  producing sibling chunks that imported each other. `vite.config.ts` now makes
  vendor groups win over source groups and keeps the `vendor-editor` group
  unsplit (single chunk, 604,516 bytes, under the 650 KiB budget). A fresh
  `vite build --mode playwright` + `vite preview` boots and redirects to
  `/auth/login`; the full Chromium mock suite passes.
- Rust tests mock external providers with WireMock / in-memory stores (provider
  adapters, retrieval, embeddings, MCP HTTP contract).

## 6. Follow-up Fixes (all verified)

- **Production bundle chunk cycle**: vendor groups now have higher priority than
  app-source groups; the `vendor-editor` group is not split by `maxSize`.
  Playwright mock E2E (11 tests) passes against the production-shaped build.
- **PC TypeScript errors (8 -> 0)**:
  - `knowledgeBrowserParentResolver.ts` imported the missing
    `resolveKnowledgeDriveSpaceId`, `normalizeDriveNodePage`, and
    `createKnowledgeDriveFolder` helpers from their owning services.
  - `knowledgeFileUploadService.ts` replaced the object-spread clone of the
    Drive uploader with a Proxy that preserves prototype methods
    (`uploadAvatar`, `uploadThumbnail`, ...) and injects the bound user space
    into every profile-upload method. The spread clone had also been dropping
    those methods at runtime.
  - Two test doubles received explicit parameter types so their recorded calls
    are typed.
- **Observability / topology / domain gates**:
  - Added `OTEL_EXPORTER_OTLP_ENDPOINT` to
    `etc/topology/overrides/cloud.production.env` and materialized
    `etc/topology/cloud.production.env` with the `aidaxuesheng.com` OEM binding.
  - `otel.rs` now resolves the OTLP/HTTP traces URL (`/v1/traces` appended to a
    base endpoint) and has unit tests; `--features otel` check passes.
  - `verify-knowledgebase-observability.test.mjs` checks the shared
    `ProblemDetail` schema (singular, per API_SPEC) and its required `traceId`.
  - `verify-knowledgebase-topology.test.mjs` validates the v5 layered topology
    (shared base, per-environment, per-profile override sources plus generated
    profiles).
  - `scripts/dev/sdkwork-knowledgebase-web-domain-routing-standard.test.mjs`
    validates multi-OEM `httpHosts` arrays, OEM brand origins derived from the
    selected binding, and deploy exposes against the full registered host set.
- **Application layering / composition**:
  - `WechatImageCropperModal` no longer calls `fetch` directly; the CORS bitmap
    loader moved to `src/utils/wechatImageBitmap.ts` (browser media capability).
    Stale gitignored compiled siblings of the component were removed.
  - `sdkwork-knowledgebase-mcp-service` component spec now declares
    `layerRole: backend-service` (the allowed vocabulary).
  - `pnpm-workspace.yaml` was synchronized with the workspace registry via
    `sync-workspace.mjs`.
  - `pnpm check:app-composition` passes.

## 7. Known Remaining Issues

- `pnpm check` (repository-wide) still reports pre-existing architecture /
  PC-hygiene findings outside the knowledgebase runtime surface; these were not
  touched by this round.
- Database-backed ignored Rust integration tests still require a PostgreSQL
  environment and were not executed.
- Third-party provider certification remains adapter-level; live provider
  credentials and load evidence are still required.

## 8. Recommended Next Industry-Alignment Work

1. OCR / multimodal ingestion (scanned PDF, images, audio/video transcripts).
2. Rerank execution (wire `rerank_enabled` to a rerank provider) and query
   rewrite/expansion stage.
3. Configurable chunking strategies per space and per-source parsing options.
4. Live third-party provider certification and real embedding-provider load
   evidence.

## 9. Follow-up Audit: Retrieval Profile Semantics (open gap)

Fresh verification this round:

- `pnpm check:knowledge-engine-spi` -> 9 evaluation tests passed, SPI standard check passed.
- `pnpm check:provider-certification` -> passed; the report records
  `liveCertifiedCount: 0` (adapter-level certification only, no live third-party
  evidence yet).

Code audit finding (not fixed yet; needs a product decision on rerank provider):

- `KnowledgeRetrievalProfile` carries `strategy`, `top_k`, `min_score`, and
  `rerank_enabled` (contract `rag.rs`).
- The Agent Kernel path applies the profile through
  `RuntimeRetrievalPlanResolver` (`agent_chat_runtime.rs`): it resolves
  `strategy` to retrieval methods and forwards `top_k` / `min_score` into the
  retrieval plan.
- The plain `retrievals.create` service (`retrieval.rs`) accepts
  `retrieval_profile_id` only as trace metadata; `KnowledgeRetrievalService`
  has no retrieval-profile store port and never reads the profile, so a profile
  attached to a direct retrieval request does not change `top_k`, `methods`,
  `min_score`, or the context budget.
- `rerank_enabled` is persisted and returned by admin CRUD but is not consumed
  by either the retrieval plan resolver or the retrieval service: no reranker is
  executed today.

Recommended next iteration:

1. Introduce a retrieval-profile resolver port in the service (or resolve it in
   the hosted layer) and apply profile defaults consistently to
   `retrievals.create` and Agent Kernel retrieval; keep explicit request fields
   as overrides and record the applied profile id in the trace.
2. Define a `KnowledgeReranker` port with a provider-backed implementation
   (cross-encoder via an authorized model route) plus a lexically-scored
   fallback, then honor `rerank_enabled`; otherwise reject it at profile
   creation with a typed validation error so the admin surface does not claim
   an unavailable capability.
3. Add mock tests: profile defaults applied, request overrides win, rerank
   reorders within the top-k window without dropping cited sources, and the
   profile-tenant mismatch fails closed.

## 10. Implemented Retrieval Enhancement

`HostedRetrievalService::retrieve` (`crates/sdkwork-routes-knowledgebase-app-api/src/runtime.rs`)
now resolves `retrieval_profile_id` before retrieval:

- Profile defaults fill only omitted request fields: an empty `methods` list is
  derived from `profile.strategy` via `retrieval_methods_for_strategy`; absent
  `top_k` and `context_budget_tokens` take the profile values; each binding's
  `min_score` is filled only when `None`. Explicit request values always win.
- A missing profile maps to `404 retrieval_profile_not_found`; a profile from
  another tenant fails closed with `403 retrieval_profile_tenant_mismatch`.
- When `rerank_enabled` is true, the returned hits are re-ranked by a
  deterministic lexical reranker (`rerank_context_fragments_by_query_overlap`):
  query-term overlap over fragment content (CJK character bigrams for
  non-ASCII tokens), stable ordering for equal overlap, no hit dropped, `rank`
  renumbered from 1. This is a deterministic fallback, not a learned
  cross-encoder.
- Helpers live in `crates/sdkwork-intelligence-knowledgebase-service/src/retrieval.rs`
  with three unit tests (profile defaults + explicit overrides, rerank order and
  no dropped hits, empty-query no-op).

Verification:

- `cargo test -p sdkwork-intelligence-knowledgebase-service --lib retrieval_profile_defaults_tests` -> 3 passed
- `cargo check -p sdkwork-routes-knowledgebase-app-api` -> passed
- `cargo test -p sdkwork-routes-knowledgebase-app-api --test retrieval_routes` -> 5 passed

Also repaired a pre-existing app-api compile blocker introduced before this
round: `crates/sdkwork-routes-knowledgebase-app-api/src/lib.rs` was missing
`mod hosted_provider;` and the `KnowledgeProviderAppService` re-export even
though `hosted_provider.rs` and the port existed and were referenced by the
runtime/open API wrappers.

Follow-up (same day): `create_context_pack` now also applies the resolved
profile through `KnowledgeRetrievalService::create_context_pack_with_profile`
(strategy-derived methods, `top_k`, per-binding `min_score`) and runs the
lexical rerank **before** the token budget truncates fragments, so the better
hits survive the cut. The explicit context-pack budget always wins. Covered by
`context_pack_applies_profile_defaults_and_reranks_before_budgeting`
(`tests/retrieval_service.rs`); retrieval_service suite 7 passed, app-api
`cargo check` passed.

Full-crate regression after these changes:
`cargo test -p sdkwork-intelligence-knowledgebase-service` -> **27 suites, 338 passed,
0 failed** (includes the new profile-defaults unit tests and the new context-pack
integration test).

Agent Kernel coverage: `SdkworkKnowledgebaseProvider::to_retrieval_request`
propagates `sdkwork.knowledge.retrieval_profile_id` metadata into
`KnowledgeRetrievalRequest.retrieval_profile_id`, and `KnowledgeAccessGateway`
forwards `KnowledgeAccessRequest.retrieval_profile_id`. Those Agent Kernel
retrievals therefore now receive the same hosted profile defaults and lexical
rerank when the profile id is present. Requests without a profile id are
unchanged.

Trace consistency follow-up: rerank now runs inside the service before trace
persistence (`retrieve_with_profile` -> `retrieve_internal`), so the persisted
trace hits and the returned ranks agree. Hosted `retrieve` calls
`retrieve_with_profile` directly and `create_context_pack_with_profile` uses it
as well, so both paths share one pipeline: profile defaults -> retrieval ->
lexical rerank -> persist trace (final order) -> context-budget truncation.
Covered by `retrieve_with_profile_persists_reranked_order_in_the_trace`
(`tests/retrieval_service.rs`); the retrieval_service suite is now 8 passed and
`cargo check -p sdkwork-routes-knowledgebase-app-api` passed.

Known limits: the rerank is lexical (no model-provider-backed cross-encoder).
The hosted profile-loading integration itself (Postgres profile store) is
covered only by compile checks and route tests that inject the service; no live
Postgres integration test was run.

## 11. Repository Gates Re-alignment (PC hygiene + architecture alignment)

- `tools/check_pc_app_hygiene.mjs` now derives the required browser
  runtime-env carriers from `apps/sdkwork-knowledgebase-pc/etc/sdkwork.deployment.config.json`
  (profile-scoped `runtime-env.<profile>.<environment>.json`) instead of the
  legacy `runtime-env.<environment>.example.json` names that commit `b73ddacd`
  deliberately removed. The desktop TOML examples are still required.
  `pnpm check:pc-app-hygiene` now passes.
- `tools/check_sdkwork_knowledgebase_architecture_alignment.mjs` now accepts the
  v5 layered topology layout (shared `base.env` / `*.base.env`,
  `environments/*.base.env`, `overrides/*.env`, plus the demo profiles) next to
  the eight canonical generated profile env files. Unknown files, missing
  canonical profiles, and retired topology vocabulary still fail.
  `pnpm check:architecture-alignment` now passes.
