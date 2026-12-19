# REVIEW-20261218 — Knowledgebase RAG 与智能体集成回归

Status: passed for RAG core and agent integration; live third-party provider
certification and real-environment load/outage evidence remain pending.
Owner: SDKWork maintainers
Application: sdkwork-knowledgebase
Scope: RAG ingestion/embedding/retrieval/context-pack chain, Agent Kernel
`KnowledgeProvider`, MCP server, `sdkwork-agents` knowledge bridge, App/Open API
surfaces.

## 1. Verdict

The knowledgebase provides RAG end to end through its owned contracts and
services, and other agents integrate through generated SDKs and provider-neutral
interfaces:

- **Ingestion**: App/Open `ingests.create`, Drive import, and Git import persist
  provider-neutral sources, documents, versions, and chunks. Index state starts
  `pending`.
- **Embedding**: the worker maintenance loop drains the durable post-ingest
  embedding backlog (`process_pending_embeddings` →
  `try_embed_document_version`), embeds chunk text through the CloudRouter
  embedding client, upserts vectors, and marks the document version indexed.
- **Retrieval**: `retrievals.create` and context packs go through
  `KnowledgeRetrievalService`; `CloudRouterEmbeddingRetrievalBackend` embeds the
  query for `vector` and `hybrid`, then delegates to
  `PgVectorLayeredRetrievalBackend` (keyword + pgvector with merged hybrid) or
  the PostgreSQL keyword store. Traces and hits are persisted with citations.
- **Agent integration**: `sdkwork-knowledgebase-agent-provider` maps the
  kernel `KnowledgeProvider` to retrieval per space mode (OKF, RAG, external),
  MCP exposes `knowledge.*` tools with verified permission scopes, and
  `sdkwork-agents` integrates through
  `sdkwork-agents-knowledgebase-bridge` using the generated App Rust SDK (both
  in-process and explicit HTTP split deployment).
- **Provider neutrality**: switching a space between OKF, native RAG, and
  tested third-party providers never changes the consumer contract.

## 2. Gap fixed in this pass

Before this pass, `KnowledgePostIngestEmbeddingService` and
`CloudRouterEmbeddingRetrievalBackend` had only error-mapping unit tests: no
test proved that ingest embedding writes vectors, that query embedding is
requested for vector/hybrid retrieval, or that keyword retrieval skips it.

Added `crates/sdkwork-intelligence-knowledgebase-service/tests/rag_embedding_pipeline.rs`:

1. Post-ingest embedding reads every chunk, calls the CloudRouter embeddings
   contract (`/v1/embeddings`, default model), and upserts one vector per chunk
   with the correct tenant/index/chunk identity.
2. Zero tenant/index/version identifiers are rejected before any provider call.
3. Hybrid retrieval embeds the query and passes the vector to the inner
   backend.
4. Keyword retrieval does not call the embeddings provider and preserves the
   absent query vector.

## 3. Verification Evidence

All commands were run from the repository root in WSL Ubuntu (the Rust toolchain
available on this host). Test counts are the reported `test result: ok` totals.

### RAG and Agent Core

| Command | Result |
| --- | --- |
| `cargo test -p sdkwork-intelligence-knowledgebase-service --test rag_embedding_pipeline` | 4 passed |
| `cargo test -p sdkwork-intelligence-knowledgebase-service --test retrieval_service --test knowledge_engine_kernel_bridge --test knowledge_engine_native` | 6 + 1 + 12 passed |
| `cargo test -p sdkwork-intelligence-knowledgebase-service --test api_markdown_ingest_pipeline --test agent_service --test knowledge_engine_space_resolver --test knowledge_engine_registry` | 4 + 4 + 6 + 1 passed |
| `cargo test -p sdkwork-knowledgebase-agent-provider` | 31 unit + 1 async bridge + 2 OKF provider + 4 provider contract passed |
| `cargo test -p sdkwork-knowledgebase-mcp-service` | 6 unit + 8 MCP HTTP contract passed |
| `cargo test -p sdkwork-routes-knowledgebase-app-api --test retrieval_routes --test agent_routes` | 5 + 4 passed |
| `cargo test -p sdkwork-routes-knowledgebase-app-api --test app_web_framework_routes` | 7 passed after auth fixture fixes |
| `cargo test -p sdkwork-routes-knowledgebase-open-api --test open_api_routes` | 18 passed |
| `cargo test -p sdkwork-knowledgebase-contract rag` | 1 RAG contract test + 1 operation-id test passed (operation_ids `rag_and_knowledge_agent_operation_ids_follow_sdkwork_resource_tree`, rag_contract `retrieval_request_supports_multi_space_hybrid_rag`) |

### Cross-Repository Agent Integration

| Command | Result |
| --- | --- |
| `cd ../sdkwork-agents && cargo test -p sdkwork-agents-knowledgebase-bridge` | 7 passed — request mapping, citation/source URI mapping, envelope unwrap, fail-closed errors, HTTP transport with forwarded dual tokens, bootstrap validation, in-process dispatch |

### API / Contract Gates

| Command | Result |
| --- | --- |
| `pnpm api:materialize:check` | passed (after `sdks/standardize-knowledgebase-sdk-family.mjs` sync) |
| `node ../sdkwork-specs/tools/check-api-operation-patterns.mjs --workspace .` | passed |
| `node ../sdkwork-specs/tools/check-api-response-envelope.mjs --workspace .` | passed |
| `node ../sdkwork-specs/tools/check-pagination.mjs --workspace .` | passed |
| `pnpm check:knowledge-engine-spi` | 9 evaluation tests passed; SPI standard check passed |

## 4. Runtime Prerequisites For Full Vector/Hybrid RAG

The code paths are complete, but real environments must satisfy:

- **Embedding provider**: CloudRouter open-api client must be resolvable
  (`SDKWORK_CLOUDROUTER_OPEN_HTTP_URL` + `SDKWORK_CLOUDROUTER_API_KEY`, or the
  service registry). Without it, post-ingest embedding is skipped and
  vector/hybrid retrieval has no query embedding; keyword retrieval still works.
- **pgvector**: vector search requires PostgreSQL with pgvector; without it the
  runtime uses the keyword-only store and hybrid degrades to keyword terms.
- **Worker**: `sdkwork-knowledgebase-worker` must be running for the durable
  embedding backlog to advance; API surfaces intentionally do not call the
  model provider.
- **Live database tests**: `hosted_runtime_routes`, `integration_ingest_flow`,
  `postgres_create_space_integration`, etc. are `#[ignore]` and need
  PostgreSQL/bootstrap environment; they were not executed in this pass.

## 5. Residual Risks

- New tests mock the CloudRouter embeddings endpoint; real provider latency,
  rate limits, embedding dimensions, and model behavior are not exercised.
- Third-party knowledge provider live certification remains pending (adapter
  tier contract certification only).
- `sdkwork-agents` in-process mode depends on the composition root installing
  the knowledgebase app-api surface; a missing installation fails closed with a
  typed error (covered by the bridge tests).

## 6. Test Environment Fix

`app_web_framework_routes.rs` had two fixture defects that made the development
auth tests host-dependent:

- It set only `SDKWORK_ENV=dev` before exercising the development auth
  fallback. IAM resolves `SDKWORK_ENVIRONMENT` first, so a host that exports
  `SDKWORK_ENVIRONMENT=production` forced those tests down the production auth
  path. The two fallback tests now set `SDKWORK_ENVIRONMENT=dev` explicitly
  while holding the test file's `ENV_LOCK`, and restore the prior value
  afterward.
- `web_framework_prefers_auth_token_tenant_and_organization_context` paired an
  `ORGANIZATION` auth token with the `TENANT`-scope `access_token_jwt` helper.
  Under the current tenant identity contract (API_SPEC §10.4) contradictory
  login scopes fail closed with 401. The test now builds a matching
  `ORGANIZATION` access token with the same tenant, organization, subject, and
  session, so it still proves the auth token supplies the resolved context.

Neither change alters production authentication behavior.
