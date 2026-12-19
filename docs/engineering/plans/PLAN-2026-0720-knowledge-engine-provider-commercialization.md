# PLAN-2026-0720 Knowledge Engine Provider Commercialization

Status: active  
Requirement: REQ-2026-0720  
Decision: ADR-20260720-knowledge-engine-provider-binding-spi-v2 (accepted)  
Owner: SDKWork Knowledgebase maintainers  
Updated: 2026-07-21

## Execution Rules

- Work in evidence loops: failing test/check, narrow implementation, narrow verification, broader
  gate, then rescan. A green mock test is not live provider certification.
- `ADR-20260720` was accepted on 2026-07-21. Any implementation that changes its public naming,
  security model, credential ownership, migration direction, or release governance requires a new
  human-reviewed decision rather than a compatibility workaround.
- Preserve prelaunch publication gates until all external evidence exists.

## Phase 0: Truth And Determinism

Status: implemented, focused verification passing.

- [x] Align catalog and vendor integration tiers/categories.
- [x] Publish runtime capabilities and reject manifest/runtime drift.
- [x] Remove fake list semantics from all adapter-tier providers.
- [x] Preserve native mode and reject ambiguous external provider inference.
- [x] Probe native infrastructure directly and active external Bindings through authenticated,
  binding-scoped credential resolution; remove unbound external health and false green.
- [x] Reject duplicate registry IDs without replacement.

Exit evidence: catalog/SPI checkers; contract, resolver, registry, adapter, and hosted health tests.

## Phase 1: SPI v2 Review Gate

- [x] Record requirement, global audit, ADR, implementation plan, migration/rollback outline.
- [x] Human architecture/data/API/SDK/security/privacy review accepted the ADR on 2026-07-21.
- [x] Create the dated `MIG-*` direct-cleanup record for the unreleased application.

Exit condition: complete. Persistence and public API implementation may proceed under the accepted
decision and `MIG-2026-0720`.

## Phase 2: Shared Runtime Foundations

- [x] Introduce the stable provider error model with safe detail and retry metadata.
- [x] Implement shared HTTP client policy, deadlines, cancellation, retries, `Retry-After`, circuit
  breaker, bulkhead, body limit, trace propagation, metrics, and redaction.
- [x] Add the standard execution-context conversion and Runtime preflight validation for
  tenant/organization/actor/data-scope/space/binding/trace/deadline before scoped HTTP execution.
- [x] Convert all ten executable adapters; fail static checks on bare HTTP clients.
- [x] Add deterministic wire/error/resilience tests and concurrency tests.

Exit condition: all adapters use the shared runtime and pass fault-injection tests with no secret or
unbounded body exposure.

## Phase 3: Explicit Binding And Management Plane

- [x] Add approved binding/credential-reference/migration persistence and RLS/index contracts.
- [x] Make the active tenant/organization/space binding the sole external resolution authority and
  instantiate adapters with the binding-owned remote resource.
- [x] Define execution-context, capability, lifecycle, binding, and Provider failure contracts; use
  the context for management authorization and scope checks.
- [x] Propagate immutable request-derived execution context through search, read, list, and sync
  SPI surfaces. `KnowledgeEngineExecutionHandle` validates tenant, organization, actor, permission,
  data scope, space, binding, trace, and deadline before engine execution; the Provider Runtime
  revalidates request tenant/space before HTTP. App API and Agent Chat preserve the authenticated
  actor and trace, and adapter clients cannot fabricate business execution contexts.
- [x] Resolve write-only credential references only after execution-handle authorization. All ten
  adapters consume one-time redacted/zeroized secrets through `bind_provider`; startup config never
  reads credentials. A typed tenant/organization/space/Binding/credential-version/actor/operation/
  trace/deadline context reaches the resolver. Development/test environment variables are
  Knowledgebase- and implementation-namespaced; files are confined to a canonical per-Provider root
  with cross-Provider and symlink escape rejection;
  staging/production local sources fail closed; managed results require an audit record identifier,
  are 64 KiB bounded, and share one five-second-or-shorter request budget across a 32-call default
  concurrency bulkhead and backend execution. Timed-out synchronous calls retain their permit until
  backend return, preventing unbounded background work; file buffers and intermediate plaintext are
  zeroized on all exits, and telemetry uses fixed safe outcomes. No secret cache exists; aggregate
  health is Binding-aware; authorization-order,
  isolation, sanitization, rotation, revocation and zero-secret regression tests are executable.
- [x] Implement credential-reference create/list/retrieve/rotate/revoke management operations with
  pre-persistence locator validation, optimistic versions, resource/version-fenced mutation audit,
  secret-safe read models, and immediate fail-closed revocation. Audit persistence accepts only
  resource type/id, URL space, expected/result version, and result status; missing Operators and
  persistence failures fail closed. Cache invalidation is not applicable until a reviewed bounded
  cache is introduced; the current no-cache policy takes effect on every operation.
- [x] Implement space-scoped Binding list/retrieve/create/update/test/activate/disable operations
  through authored OpenAPI and regenerated TypeScript/Rust backend SDKs.
- [ ] Integrate an approved production secret-manager/KMS backend through the implemented resolver
  injection boundary; prove TLS and request/connect timeouts, durable audit retention, least-
  privilege policy, availability, rotation/revocation drills, and complete credential operator
  runbooks. Generic injection and local contract tests do not close this gate.
- [x] Implement Provider migrate control-plane operations through the recoverable migration worker
  and generated TypeScript/Rust backend SDKs. Provider sync remains capability-gated on each
  adapter and is not represented as a fake migration data-copy operation.
- [x] Add worker ownership, idempotency, leases, checkpoints, optimistic concurrency, atomic
  cutover/rollback, bounded batches, structured results, and transition audit.
- [x] Add the Provider management UI in the dedicated
  `sdkwork-knowledgebase-pc-admin-provider` backend-admin package. It uses the composed backend SDK
  through admin-core, server cursor pages, write-only locator inputs, optimistic versions,
  lifecycle/capability-aware Binding actions, migration rollback guards, permission denial, safe
  errors, empty/loading states, and package-owned i18n.

Exit condition: SQLite and PostgreSQL behavior, API/SDK gates, tenant/actor/data-scope isolation,
concurrency, and lifecycle recovery tests pass.

## Phase 4: Migration And Rollback

- [x] Apply the approved prelaunch direct cutover with no source resolver, dual read, dual write,
  compatibility alias, or feature flag.
- [x] Produce a bounded prelaunch data report for active external spaces that have no active
  Binding. The read-only SQLx read model applies tenant/organization predicates and opaque keyset
  pagination in SQL, excludes spaces with an active Binding, retains spaces with only non-active
  Bindings, never reads source order, and exposes no credential or remote-resource identifiers.
  The dedicated Worker report command is documented in
  `docs/runbooks/RUNBOOK-provider-binding-readiness.md`; administrators must still create, test,
  and activate every Binding explicitly.
- [ ] Pilot explicit binding by tenant, validate retrieval quality and SLOs.
- [x] Prove atomic cutover, retained predecessor, observation-window claim deferral, stale-worker
  fencing, and rollback on SQLite. Release PostgreSQL and live-provider proof remains an exit gate.
- [x] Remove source-based Provider selection in the same binding cutover.
- [x] Remove `KnowledgeSourceStore`, source metadata parsers, and legacy runtime constructors from
  every external adapter; prove Binding-owned remote-resource traffic and enforce the boundary in
  SPI/catalog static checks.

Exit condition: release-environment PostgreSQL migration, cutover, outage, rollback, reconciliation,
and backup/restore evidence is attached.

## Phase 5: Certification And Commercial Exit

- [x] Require health success/degradation, search, read, and unsupported-list contract evidence for
  all ten adapter-tier providers; keep live certification explicitly pending.
- [x] Add a versioned offline evaluation runner with Recall@K, MRR, nDCG@K, citation correctness,
  failure-rate, P95 latency, empty-query thresholds, and failure exit status.
- [x] Add the production-domain evaluation evidence contract and anti-fabrication gate. It rejects
  contract fixtures, duplicate/unknown runs, invalid schemas, negative latency, insufficient query
  and rejection coverage, fewer than two reviewers, mutable Provider versions/commits, stale
  evidence, missing or digest-mismatched dataset/results/report artifacts, and metrics that differ
  from deterministic recomputation. Scored/rejection queries and artifact bytes are bounded, all
  referenced files resolve inside the certification artifact root, and future dates fail closed.
- [x] Versioned Provider contract suite `1.0.0` for capability, authentication, error mapping,
  resilience, tenant/space isolation, and health. All ten executable adapters pass their complete
  owned crate suites; evidence sources are SHA-256 fingerprinted and commands execute without a
  shell. This is local contract certification only.
- [x] Add versioned load/SLO and outage-recovery evidence contracts with bounded raw artifacts and
  deterministic recomputation. The gate rejects unknown or secret-bearing fields, policy weakening,
  insufficient multi-tenant/operation coverage, threshold violations, missing fail-closed/alert/
  trace behavior, retry storms, secret leaks, cross-tenant violations, stale provenance, and digest
  mismatches. Positive tests use temporary fixtures and are not production evidence.
- [ ] Replace the contract sample with reviewed production-domain golden datasets and collect
  version-pinned results for every production-tier provider.
- [ ] Live certification matrix for every production-tier provider/upstream version.
- [ ] Licensing/redistribution, data processing/residency/retention/deletion, vulnerability, SBOM,
  provenance, load, SLO, alert, outage, rollout, rollback, and operator runbook evidence.
- [ ] Full `pnpm check`, `pnpm verify`, `pnpm test`, PostgreSQL, frontend, Playwright, API/SDK,
  security, supply-chain, and release gates on the immutable release candidate.

Exit condition: no open P0/P1 finding, every P2 has an owner and approved disposition, all automated
and external evidence is green, human reviewers sign off, and publication governance is activated.

## Continuous Rescan

After each phase, scan for capability drift, native-only health filtering, source-order selection,
duplicate registration, direct HTTP client construction, raw secrets, unbounded reads/retries,
missing scope/trace/deadline, fake success, full-list pagination, untested provider versions, and
documentation claiming more than the evidence proves.

## 2026-07-20 Credential Boundary Evidence

- `cargo test --no-run -p sdkwork-intelligence-knowledgebase-service -p sdkwork-routes-knowledgebase-backend-api -p sdkwork-routes-knowledgebase-app-api`: passed in an isolated target directory.
- Full service/backend/app package tests: passed, including service `87/87`, execution ordering
  and bounded health `6/6`, App API `24/24`, hosted routes `50/50`, and backend context/security
  tests.
- Full Dify, RAGFlow, Onyx, AnythingLLM, Open WebUI, Flowise, Chroma, Qdrant, Weaviate, and
  Haystack package matrices: passed.
- `node tools/check_knowledge_engine_spi_standard.mjs` and
  `node tools/check_external_knowledge_engine_catalog.mjs`: passed; the latter validates 12 catalog
  vendors and all executable adapter credential boundaries.
- SDKWork response envelope, pagination, SDK ownership/consumer imports, application layering, Rust
  composition, component port, documentation, diff hygiene, and identity naming checks: passed.
  Root `pnpm check` currently stops in API materialization because concurrent site-publication route
  changes have not regenerated
  `sdks/_route-manifests/app-api/sdkwork-routes-knowledgebase-app-api.route-manifest.json`. The
  Provider SPI check passes independently; this task does not run the mutating materializer for an
  unaccepted public API change.
- `check-api-operation-patterns.mjs` remains red because
  `POST /backend/v3/api/knowledge/okf/index/rebuild` is still exposed as `create` with `201` instead
  of the standard `rebuild` command with `200` or async `202`; public naming review is required
  before changing the authored route, OpenAPI, and generated SDK surface.
- Locked route test-target compilation reaches all Provider/service/repository/route dependencies,
  then stops because concurrent site-publication changes removed `paths::SPACE_SITE` while
  `tests/integration_commerce_routes.rs` still references it. The security suite passes `28/29` and
  is separately red because the same concurrent work removed `hosted_upload.rs` while its
  upload-session ACL assertion remains. These public API/security test conflicts are not guessed,
  bypassed, or deleted under ADR-20260720.
- Source configuration closure completed on 2026-07-21: `etc/` owns the profile index and topology
  values, the app manifest contains discovery pointers only, and source-config/topology/deploy
  validation passes. Production rollout values still require normal release review and evidence.
- Live browser/open/backend API smoke tests were skipped because no release-environment URLs and
  credentials were configured. Evidence scope remains implementation/contract only and does not
  satisfy live Provider certification, production PostgreSQL, migration/rollback, load/SLO,
  supply-chain, rollout/rollback, or release gates.

## 2026-07-20 Provider Management Plane Evidence

- The backend authority contains 16 Provider management operations: five credential-reference,
  seven space-scoped Binding, and four space-scoped migration operations. Every operation uses dual-token
  `WebRequestContext`, `knowledge.platform.manage`, standard SDKWork v3 envelopes, numeric
  `ProblemDetail` errors, mutation audit, and cursor pagination where applicable.
- Credential create/rotate applies the runtime environment policy before persistence without
  loading a secret. Development/test accepts only
  `env://SDKWORK_KNOWLEDGEBASE_PROVIDER_SECRET_<PROVIDER_CODE>_*` or a syntactically valid
  `file://` path under the configured per-Provider root; resolution repeats canonical containment
  and rejects cross-Provider selection or symlink escape.
  Staging/production accepts only `secret://knowledgebase/provider/...` through an injected managed
  provider and the default constructor fails closed without one. Read/list responses have no
  locator or fingerprint field. Rotation and revocation are version-fenced; the no-cache resolver
  observes the current version on every authorized operation.
- `cargo test -p sdkwork-intelligence-knowledgebase-repository-sqlx --test provider_binding_store`
  passes `3/3`, covering tenant/organization isolation, store-level pagination, stale versions,
  rotation, revocation, and fail-closed resolution.
- The targeted Hosted runtime management test passes the real SQLite route/service/store stack for
  credential create/list/rotate/revoke and Binding create/update, wrong-space denial, stale-version
  conflict, string int64 wire fields, command envelopes, invalid locator rejection, and secret
  non-disclosure.
- TypeScript and Rust backend SDK generation was applied with reviewed generator fingerprints. A
  second dry-run reports `hasChanges=false` and `hasDestructiveChanges=false` for both. Credential
  Binding, and migration list methods return named Page models instead of untyped records/JSON values.
  Generated TypeScript build and generated Rust `cargo check` plus `cargo test --no-run` pass. The
  generator's npm-based TypeScript publish helper
  remains unusable in this pnpm workspace because npm attempts to rebuild the pnpm-store Rollup
  package without Rollup's repository-only build dependencies; repository-native pnpm build is the
  accepted code verification for this round, not release publication evidence.
- `api:materialize:check`, SDK ownership, app SDK consumer imports, API response envelope, and
  pagination gates pass. Operation-pattern validation has no Provider management violation; its
  only remaining failure is the separately reviewed OKF rebuild public contract.
- Resource-aware Provider audit persistence tests pass `20/20` in the observability crate. Full
  service, SQLx repository, backend route, and app route suites pass. Security, observability,
  launch-readiness, Phase 2 readiness, frontend lint, and backend
  admin SDK-consumer tests pass independently.
- API assembly materialization is idempotent, the standalone gateway consumes the assembly through
  `ApiAssembly::from_environment`, structure verification passes, and the canonical gateway compiles.
  The legacy Phase 1 verifier is now read-only: it uses materialization/SDK/assembly checks and never
  deletes local generated SDK artifacts. Root `pnpm verify` currently stops on ignored local `dist/`
  build output until an approved clean is run; this is not release publication evidence.

## 2026-07-20 Provider Migration Plane Evidence

- The migration store implements idempotent creation, one active migration per space, bounded
  cursor pagination, expiring owner/token leases, stale-claim fencing, optimistic versions,
  checkpointed phase transitions, observation-window claim deferral, and terminal failure state.
- Cutover and rollback update the operation plus both Bindings in one database transaction. The
  predecessor Binding and both remote resources are retained; no worker path deletes or fabricates
  Provider data. `pre_provisioned_target` is the explicit preparation mode until a separately
  reviewed data-transfer capability exists.
- The Worker processes one durable phase per claim and reports processed, completed, rolled-back,
  and failed counts. `SDKWORK_KNOWLEDGEBASE_WORKER_PROVIDER_MIGRATION_BATCH_SIZE` and
  `SDKWORK_KNOWLEDGEBASE_WORKER_PROVIDER_MIGRATION_LEASE_SECONDS` are independent operational
  controls. Every phase emits a durable, field-whitelisted system audit event.
- Backend routes provide create/list/retrieve/rollback under the exact URL space scope. Public DTOs
  expose decimal-string int64 fields and never expose checkpoint, claim owner/token, or lease data.
  The TypeScript and Rust generator plans contained no destructive changes; repeated dry-runs are
  idempotent, and both generated packages build/check successfully.
- Repository tests cover lifecycle, idempotency, exclusivity, lease recovery, failed-state rollback,
  atomic cutover/rollback, and observation deferral. The Hosted runtime test covers the real auth,
  route, service, Worker, SQLx, envelope, pagination, wrong-space hiding, cutover, and rollback path.
- This evidence is implementation-level SQLite proof, not release approval. Production PostgreSQL,
  live Provider quality/SLO, backup/restore, outage simulation, load, security/privacy, supply-chain,
  immutable artifact, and operator sign-off remain mandatory.

## 2026-07-20 Provider Certification v2 Evidence

- `provider-certification.manifest.json` schema v2 separates local `contractCertification` from
  `liveCertification`. Ten executable Providers are locally `passed`; LangChain and LlamaIndex are
  non-executable catalog entries and remain `not-applicable`; `liveCertifiedCount` is exactly zero.
- Contract suite `1.0.0` requires capability, authentication, error mapping, resilience, isolation,
  and health evidence. Every evidence path must exist, its combined SHA-256 fingerprint must match,
  and each structured `cargo test -p <owned-adapter> --all-targets` command is shell-free and
  injection-checked. All ten adapter commands passed across the recorded executions.
- Live promotion requires a pinned upstream version and current, immutable release evidence under
  `docs/releases/provider-certification/`. The evidence index and each quality, contract, load/SLO,
  outage-recovery, licensing, and security/privacy artifact carry SHA-256 digests. The schema also
  binds the adapter commit, workflow run, reviewer, expiry, and approved legal/security gates.
- The checked-in template is deliberately `draft` with a template-only kind and pending approvals;
  a regression test proves it cannot be accepted as certified evidence. These controls prevent
  local mock results or placeholder documents from manufacturing production status.

## 2026-07-21 Provider Evidence Hardening

- The quality-evaluation evidence schema requires at least 50 scored production-domain queries,
  at most 5,000 scored queries, between 3 and 500 rejection cases, two distinct reviewers, a pinned
  upstream version and adapter commit, and digest-bound dataset, raw results, and evaluation report
  files no larger than 32 MiB each. The gate validates exact
  one-to-one query runs and deterministically recomputes all metrics. Its positive test uses only an
  ephemeral test tree; no production golden dataset or passing Provider result is checked in.
- The operational evidence policy requires at least 30 minutes, 10,000 requests, concurrency 8,
  two tenants, at most 100,000 samples, and 32 MiB artifacts for search, document read, and health.
  Artifact real paths must remain inside the evidence root and completion dates match `verifiedAt`.
  It recomputes aggregate
  and per-operation failure, availability, P95, and P99 values from the digest-bound raw result.
  Outage evidence recomputes detection and recovery for timeout, rate-limit, upstream 5xx,
  authentication, malformed-response, and bulkhead-saturation scenarios and requires fail-closed,
  alert, trace, no-retry-storm, no-secret-leak, and tenant-isolation evidence. The eight Provider
  certification tests pass; no real release-environment load or outage artifact is attached.
- Quality, operational, and live release evidence now share one certification-artifact boundary
  for repository-path normalization, real-path containment, regular-file checks, byte limits, and
  SHA-256. Provider certification passes `8/8`; the SPI/evaluation suite passes `9/9`.
- The Provider Binding readiness Worker binary passes locked Cargo check. All ten executable
  Provider crates pass all-target Clippy with warnings denied; the remaining five static-message
  `format!` calls were removed without lint suppressions.
- Provider SPI, all ten re-fingerprinted contract certifications, component-port binding,
  application layering, Rust backend composition, pagination, locked Rust checks, strict Clippy and
  diff hygiene pass. Root `pnpm check` is red on concurrent live-wiki terminology; root `pnpm test`
  passes topology and frontend before stopping on stale Drive import contract test fields. A
  concurrent, not-yet-accepted site-publication change also removed the upload-session
  implementation while a security test still asserts it. Subsequent work completed the reviewed
  single-authority source configuration migration to `etc/`; the unresolved public API decisions
  remain outside this ADR.

## 2026-07-20 Provider Management UI Evidence

- `/admin/providers` is lazy-loaded from the normalized private backend-admin capability package,
  not from an app/user feature. The existing `/admin` overview links to it and remains unchanged.
- Credential reference list/create/rotate/revoke, space Binding list/create/update/test/activate/
  disable, and migration list/create/rollback call only the composed Knowledgebase backend SDK via
  admin-core. No raw HTTP, manual authorization header, local DTO fork, or generated transport import
  exists in the feature package.
- Credential locators use password inputs with autocomplete disabled and appear only in create/
  rotate requests. Returned rows contain only the secret-safe API model. Commands submit the current
  decimal-string version; Binding activation is enabled only after tested `health` and `search`
  capabilities, and rollback is enabled only for backend-supported states.
- Three operational tables request 20-row cursor pages and maintain bounded previous/next history.
  Six Vitest tests cover action rules, cursor/version SDK calls, permission denial, loading, empty,
  sanitized error, and successful capability-aware rendering. PC TypeScript, app composition,
  SDK-consumer, hygiene, shell/admin-core tests, and production Vite build pass; the isolated Provider
  feature chunk is 25.99 kB (8.26 kB gzip).
- Browser routing redirects unauthenticated access to
  `/auth/login?redirect=/admin/providers`, proving the admin route is protected. A real local admin
  visual acceptance run is blocked by existing IAM PostgreSQL drift: standalone bootstrap attempts
  to recreate `iam_session_service_account_credential_fk` and fails closed. No migration was changed
  or bypassed; release-environment operator/visual acceptance remains mandatory.

## 2026-12-17 Provider Default And CloudRouter Storage Center Integration

- Added the tenant/organization-scoped `kb_provider_default` singleton with a
  built-in OKF fallback, optimistic versioning, implementation validation, and
  same-implementation credential validation through
  `GET/PUT /backend/v3/api/knowledge/provider_default`. The shared contract is
  `providerDefault.retrieve` / `providerDefault.update`; the TypeScript and
  Rust SDK inputs were regenerated from the SDK-family OpenAPI authority (55
  backend operations).
- Added `0010_provider_default.up.sql`, folded the table and RLS enrollment into
  the baseline, registered the table in the database contract, and added the
  missing legal-hold table to the baseline RLS list so
  `node tools/check_organization_scope_sql.mjs` passes for all 42 organization
  tables.
- Extracted the Provider admin workspace and transport into the lightweight
  `sdkwork-knowledgebase-pc-admin-provider-ui` package. Knowledgebase keeps its
  `/admin/providers` page; CloudRouter mounts the same package through its own
  generated Knowledgebase backend SDK client and session auth boundary. The
  storage center sidebar now has a Knowledge Base group with
  `knowledgeDefaultProvider` and `knowledgeProviders` entries.
- Verification completed: provider admin Vitest `7/7`; CloudRouter storage
  integration Vitest `3/3`; CloudRouter sidebar runtime `12/12`; backend and
  app route `cargo check` exit 0; provider contract tests `5/5`; native/resolver
  tests `18/18`; API operation, envelope, pagination, `api:materialize:check`,
  SDK regeneration drift check, Knowledge Engine SPI, organization SQL, and
  database framework checks passed. Generated SDK build completed; its build
  artifacts were removed by the generator-owned regeneration pass.
- Remaining failures are outside this change and were already present at HEAD:
  the repository `etc/topology` profiles fail the architecture-alignment check,
  and the PC typecheck has pre-existing diagnostics in the Knowledgebase
  knowledge/upload packages and unrelated CloudRouter packages. CloudRouter
  typecheck reports no source-linked Knowledgebase diagnostic after this work.

## 2026-12-17 Alibaba, Volcengine, Tencent Cloud, And Huawei Cloud Providers

- Added four independent Rust adapter crates, each owning its vendor API,
  authentication, response mapping, configuration, and contract tests:
  `sdkwork-knowledgebase-engine-aliyun`, `-volcengine`, `-tencentcloud`, and
  `-huaweicloud`. None depends on another vendor crate; all publish the shared
  `KnowledgeEngine` search/read/health SPI through `ProviderRuntime` and active
  Provider bindings.
- Alibaba Cloud Model Studio Knowledge (Bailian): DashScope RAG index
  retrieval/search plus `index/chunklist` chunk read. Volcengine VikingDB
  Knowledge Engine: `search_knowledge` plus `point/info` point read. Tencent
  Cloud LLM Knowledge Engine (LKEAP): `RetrieveKnowledge` with TC3-HMAC-SHA256
  request signing and `secretId:secretKey` / JSON pair credential parsing.
  Huawei Cloud AppStage Knowledge Center: `embed-datas` retrieval plus chunk
  read by id. Each adapter keeps `list`, `ingest`, and `syncSources` explicitly
  unsupported at adapter tier.
- Wired all four into `knowledge_engine_adapters.rs`, added directory manifests,
  contract certification entries, all six required evidence dimensions, and
  refreshed the ten pre-existing drifted fingerprints after running all 14
  external adapter test suites. `check_external_knowledge_engine_catalog.mjs`
  now passes all 16 vendors and `check_knowledge_engine_spi_standard.mjs`
  passes.
- Extended the Knowledgebase/CloudRouter default Provider selector with the
  four new implementation ids. The app-api/open-api contracts remain
  vendor-neutral: clients continue to use the existing retrieval, ingest,
  document, and provider-binding operations while backend bindings select the
  concrete cloud adapter.
- Verification completed: all 14 external adapter crates passed contract tests,
  four new crates passed `cargo check`, `cargo fmt --check` passed for the new
  crates, the external catalog and Knowledge Engine SPI checks passed, and
  provider fingerprints were recomputed from the passing evidence.

## 2026-12-17 Provider Regression, Drive-First Sync, And Admin Catalog

- Added `providerCatalog.retrieve` (`GET /backend/v3/api/knowledge/provider_catalog`)
  so the Provider admin can render the runtime-registered implementations, their
  knowledge mode, display name, and tested capability snapshot instead of
  relying only on a static list. Regenerated the backend OpenAPI mirrors and
  TypeScript/Rust SDKs (56 backend operations) and added the Provider Catalog
  server and admin UI tests.
- Fixed the admin permission regression: the backend accepts the exact
  `knowledge.platform.manage` permission and the documented global `*`
  break-glass, while a domain wildcard such as `knowledge.*` must not open the
  admin console. The admin-core test now reflects the server boundary.
- Extended the KnowledgeEngine SPI with `sync_document` and added a Drive-first
  upload/sync path: uploaded files are stored in SDKWork Drive, imported into
  provider-neutral source/document/version/chunks, then synchronized to the
  active external binding when the binding advertises `Ingest`. Dify implements
  `POST /datasets/{dataset_id}/document/create-by-text` and RAGFlow implements
  empty-document creation plus manual chunk addition; both advertise `Ingest`;
  other adapters keep `Ingest` disabled and stay explicitly `Unsupported` rather
  than reporting a fake sync. Successful syncs persist the Provider
  implementation and remote document linkage in the source metadata; the
  Drive-backed original and local knowledge remain authoritative.
- Added local-mock contract tests in every one of the 14 provider crates for
  descriptor capabilities, explicit `list_documents` unsupported behavior, and
  explicit `sync_sources` unsupported behavior. Existing per-provider Wiremock
  tests continue to cover health, search, and read.

## 2026-12-18 Provider Regression Closure

- Re-derived the Provider certification execution-plan expectation from the
  manifest's passed contract entries (14 executable providers) instead of the
  stale hard-coded count (10). Removed production source-hygiene wording that
  described unavailable behavior as unfinished implementation.
- Moved the SDK-facing Provider administration transport and cursor/version
  contracts into the new `sdkwork-knowledgebase-pc-admin-provider-commons`
  package. The shared `sdkwork-knowledgebase-pc-admin-provider-ui` feature
  package now consumes that commons port, satisfying the frontend composition
  boundary while keeping the generated backend SDK isolated behind one owner.
  Knowledgebase and CloudRouter workspaces and lockfiles declare and link the
  commons package consistently.
- Added the shared `sdkwork_utils_rust::is_blank` helper to the Alibaba,
  Volcengine, Tencent Cloud, and Huawei Cloud adapters and covered their
  existing contract tests.
- CloudRouter now remounts the shared Provider workspace when the storage-center
  menu switches between the default-Provider and Provider-management entries,
  clears a stale default credential when the selected implementation changes,
  and carries `VITE_SDKWORK_KNOWLEDGEBASE_BACKEND_API_BASE_URL` through the
  browser environment contract and client-env materialization.

Verified during this pass:

- `cargo test -p sdkwork-knowledgebase-contract knowledge_engine` passed.
- `cargo test -p sdkwork-intelligence-knowledgebase-service knowledge_engine` passed.
- `cargo test -p sdkwork-knowledgebase-engine-aliyun -p sdkwork-knowledgebase-engine-volcengine -p sdkwork-knowledgebase-engine-tencentcloud -p sdkwork-knowledgebase-engine-huaweicloud` passed (all four contract suites).
- `pnpm check:provider-certification`, `pnpm check:knowledge-engine-spi`,
  `pnpm check:external-engine-catalog`, `pnpm check:utils-integration`,
  `pnpm check:source-hygiene`, and the API operation, envelope, and pagination
  validators passed.
- Provider admin Vitest passed (`8/8`); CloudRouter storage-center Vitest
  passed (`30/30`); CloudRouter sidebar runtime passed (`12/12`); browser env
  contract tests passed (`21/21`); CloudRouter application env check passed
  (`68/68`). Frozen-lockfile installs passed in both workspaces.
- Remaining repository-wide failures are pre-existing and outside this
  Provider change: Knowledgebase architecture alignment reports unchanged
  `etc/topology` profile naming, PC hygiene reports missing runtime-env
  examples, app composition reports the WeChat cropper raw-HTTP files and
  pnpm workspace catalog drift, and CloudRouter app composition reports
  missing unrelated consumer overlays and edge env declarations.

## 2026-12-18 App And Open API Provider Switching

- Added the shared `UpdateKnowledgeSpaceProviderRequest` and
  `KnowledgeSpaceProviderSelection` contracts. A switch accepts a registered
  implementation, an optional `bindingId`, and an optional optimistic
  `expectedBindingVersion`; the response reports the effective knowledge mode,
  implementation descriptor identity, capabilities, and the active external
  binding's safe read model.
- App API now exposes `providerCatalog.retrieve`,
  `spaces.providerBindings.list`, and `spaces.provider.update`. Reading uses
  space Reader ACL and switching uses space Owner ACL through the existing
  Drive-backed access check; no platform-wide permission is required. The
  app API never accepts or creates credential material.
- Open API projects the same three operations under `/knowledge/v3/api` and
  requires the exact `knowledge.platform.manage` scope on the route manifest
  plus an attributable actor. The hosted adapter rechecks the scope before
  calling Provider services.
- Provider services gained space-actor methods
  (`registered_provider_catalog_for_actor`, `list_bindings_for_actor`,
  `get_binding_for_actor`, `activate_binding_for_actor`) that enforce
  `data_scope.allowed_space_ids` without granting credential management rights.
  Switching to external activates an already-tested health/search binding and
  then updates the space mode; switching to native OKF initializes the standard
  bundle when missing; native RAG switches directly.
- Open API additionally projects the existing `spaces.list` and
  `documents.content.list` capabilities so external integrations can discover
  spaces and read extracted document content without app-session access.
- Open API also projects `spaces.retrieve` and `documents.versions.list`, so a
  caller can read one space and the version history behind a document.
- Restored the missing `spaces.list` entry in the app route manifest; the app
  manifest now matches all 79 OpenAPI operations and the HTTP route manifest.
- The authored OpenAPI alignment now generates Provider schemas and the three
  app operations, and the open-api materializer projects them with
  `knowledge.platform.manage`. The app SDK now has 79 operations and the open
  SDK 16; both TypeScript SDKs and the app Rust SDK were regenerated through
  `tools/knowledgebase_sdk_generate.mjs`.
- `CreateKnowledgeSpaceRequest.knowledgeMode` is now optional at the contract
  level: when omitted, the app and backend creation paths resolve the
  tenant/organization default Provider and initialize the space with that
  Provider's knowledge mode. An explicit mode still overrides the default.
  OpenAPI carries the same behavior in the request field description.

Verification during this pass:

- Contract tests (`8/8`) cover string-int64 request/response round-trips for the
  new selection contract; Provider service tests (`3/3`) cover space-scoped
  actor authorization without platform permission.
- Space contract tests (`5/5`) cover omitted versus explicit initial
  `knowledgeMode`; space-initialization tests (`9/9`) pass with the optional
  mode and backend/app default-provider resolution compiled.
- New app route tests (`2/2`) cover catalog, binding-list envelopes, and the
  `spaces.provider.update` request/response; open route tests (`18/18`) cover
  the new manifest entries and exact platform-management permission.
- `pnpm api:materialize:check`, app/open SDK drift checks, API operation-pattern,
  response-envelope, and pagination validators all pass.
- Generated app and open TypeScript SDK publish checks/builds pass; the
  generated app Rust SDK passes `cargo check` in the WSL toolchain (the Windows
  generator wrapper cannot invoke cargo without the WSL toolchain path).

## 2026-12-18 RAG And Agent Integration Regression

- Added `tests/rag_embedding_pipeline.rs` in
  `sdkwork-intelligence-knowledgebase-service`: post-ingest embedding writes
  one vector per chunk through the CloudRouter embeddings contract;
  invalid zero identifiers never call the provider; hybrid retrieval embeds
  the query; keyword retrieval skips embedding.
- Verified the RAG chain end to end across service tests (retrieval, context
  packs, traces, ingest pipeline, native OKF/RAG engines, space mode resolver)
  and agent integration surfaces (Agent Kernel provider in this repository,
  MCP server, `sdkwork-agents-knowledgebase-bridge`, App retrieval/agent routes,
  Open API retrieval/context-pack routes).
- Fixed `app_web_framework_routes.rs`: explicit dev posture for auth-fallback
  tests and a matching ORGANIZATION access token for the auth-token context
  test. The previous fixture paired an ORGANIZATION auth token with a TENANT
  access token and was rejected by the current tenant-identity contract.
- Full findings and reproducible commands are in
  `docs/engineering/reviews/REVIEW-20261218-rag-agent-integration-regression.md`.
