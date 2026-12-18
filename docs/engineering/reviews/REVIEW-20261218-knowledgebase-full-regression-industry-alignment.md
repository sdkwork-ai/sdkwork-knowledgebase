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
| Knowledgebase service (full crate) | `cargo test -p sdkwork-intelligence-knowledgebase-service` | 27 suites, **334 passed**, 0 failed |
| Security gates | `pnpm test:security` | **36 + 4 passed** |
| Phase-2 readiness | `pnpm test:phase2-readiness` | passed |
| Smoke | `pnpm test:smoke` | passed |
| Node E2E bootstrap | `pnpm test:e2e` | passed |
| Playwright mock E2E | `cd apps/sdkwork-knowledgebase-pc && pnpm exec playwright test` | 11 tests blocked at boot by a production-bundle module-init error; Vite dev server boots (see section 5) |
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
  agent writing and the authenticated shell (11 tests, Chromium). Chromium was
  installed and the suite executed, but all 11 tests fail before the shell
  renders: the production-shaped bundle throws
  `Cannot read properties of undefined (reading 'empty')` at module
  initialization in `feature-wechat-publish` chunk
  (`dist/standalone/prod/assets/feature-wechat-publish-x8J-AKqq.js`).
  The Vite dev server boots normally and redirects to `/auth/login`, so this
  is a production-build/chunk-initialization issue rather than an API mock
  failure. It requires a follow-up on the `advancedChunks`/`feature-wechat-publish`
  split (ProseMirror module initialization order).
- Rust tests mock external providers with WireMock / in-memory stores (provider
  adapters, retrieval, embeddings, MCP HTTP contract).

## 6. Known Pre-existing Issues (not introduced by this feature work)

- `test:topology` still fails because the repository's `etc/topology` layout is
  the pre-v5 `base.env`/`cloud.base.env` form while the updated standard expects
  only `deploymentProfile.environment` files.
- `test:observability` and `test:launch-readiness` expect
  `OTEL_EXPORTER_OTLP_ENDPOINT` in `etc/topology/cloud.production.env`; the
  current OEM-materialized production env omits it.
- `test:web-domain-routing-standard` expects single `httpHost` entries and
  `sdkwork.com` hosts; `specs/topology.spec.json` now models multi-host OEM
  domains and the resolved env uses the OEM domain (`aidaxuesheng.com`).
- `pnpm --dir apps/sdkwork-knowledgebase-pc lint` has 8 pre-existing TypeScript
  errors in unrelated files; none are in files touched by this round.
- Knowledgebase app composition still reports the pre-existing WeChat cropper
  raw-HTTP findings and pnpm-workspace registry drift.
- Playwright mock E2E is blocked by the production bundle module-init error
  described in section 5. `vite preview` serves the page but the main shell
  never mounts; the Vite dev server boots and renders the login route.

## 7. Recommended Next Industry-Alignment Work

1. OCR / multimodal ingestion (scanned PDF, images, audio/video transcripts).
2. Rerank execution (wire `rerank_enabled` to a rerank provider) and query
   rewrite/expansion stage.
3. Configurable chunking strategies per space and per-source parsing options.
4. Production deployment config migration to v5 topology and OTLP endpoint.
5. Live third-party provider certification and real embedding-provider load
   evidence.
