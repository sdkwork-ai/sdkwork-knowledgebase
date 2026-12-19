# Cloud Knowledge Provider Adapters

Status: adapter tier, contract-certified locally; live provider certification remains pending.

## Unified Boundary

The four cloud vendors are separate Rust crates. Each owns its vendor request
shape, authentication, response normalization, error mapping, and test fixture.
Handlers, services, app-api, and open-api never depend on a vendor crate's
request or response types. They depend only on the Knowledgebase
`KnowledgeEngine` SPI and the existing Provider binding operations.

Every adapter uses the shared `ProviderRuntime` for bounded, observable outbound
HTTP and requires an active, tested, and activated space-scoped Provider binding.
The binding supplies the credential reference and the remote knowledge-base
resource id. The runtime exposes only `health`, `search`, and `read_document`;
document enumeration, ingestion, and source sync remain explicit `Unsupported`
operations and stay in the vendor console at adapter tier.

## Vendor Mapping

| Vendor | Implementation id | Search | Read | Configuration |
| --- | --- | --- | --- | --- |
| Alibaba Cloud Model Studio Knowledge (Bailian) | `engine.knowledge.external.aliyun` | DashScope `POST /api/v1/indices/rag/index/retrieve` | `POST /api/v1/indices/rag/index/chunklist` by `docId` | API key bearer; base URL from `SDKWORK_KNOWLEDGEBASE_ALIYUN_BASE_URL`; index id is the binding resource |
| Volcengine VikingDB Knowledge Engine | `engine.knowledge.external.volcengine` | `POST /api/knowledge/collection/search_knowledge` | `POST /api/knowledge/point/info` by `point_id` | API key bearer; `SDKWORK_KNOWLEDGEBASE_VOLCENGINE_BASE_URL`; project from `SDKWORK_KNOWLEDGEBASE_VOLCENGINE_PROJECT`; knowledge-base id is the binding resource |
| Tencent Cloud LLM Knowledge Engine (LKEAP) | `engine.knowledge.external.tencentcloud` | `RetrieveKnowledge` (`lkeap`, version `2024-05-22`) | Retrieval record by title and ordinal through the same retrieval API | TC3-HMAC-SHA256 with SecretId/SecretKey; region from `SDKWORK_KNOWLEDGEBASE_TENCENTCLOUD_REGION`; knowledge-base id is the binding resource |
| Huawei Cloud AppStage Knowledge Center | `engine.knowledge.external.huaweicloud` | `POST /v1/knowledge-bases/{id}/embed-datas` | Retrieval result by chunk id through the same retrieval API | Platform API key bearer; `SDKWORK_KNOWLEDGEBASE_HUAWEICLOUD_BASE_URL`; knowledge-base id is the binding resource |

Optional `*_INDEX_ID` / `*_KNOWLEDGE_BASE_ID` environment variables provide a
default resource for direct connector health checks. An active binding always
overrides them with `remote_resource_id`. Self-hosted/private targets require
the per-vendor `*_ALLOW_PRIVATE_NETWORK` opt-in.

Tencent Cloud's credential locator resolves to a single secret string. Provide
either `secretId:secretKey` or JSON with `secretId` and `secretKey`; the adapter
zeroizes both parts and never logs them. Alibaba, Volcengine, and Huawei use the
resolved secret as a bearer API key.

## Switching Providers

Provider selection remains the existing Knowledgebase binding lifecycle:

1. Create a credential reference for the target vendor implementation.
2. Create a space-scoped Provider binding with the vendor knowledge-base or
   index id as `remoteResourceId`.
3. Test health and search capabilities, then activate the binding. Activating a
   new binding atomically disables the previous active binding for the space.
4. Use the existing Provider migration operation when a recoverable cutover is
   required.

The app-api and open-api stay vendor-neutral. Callers continue to retrieve,
ingest, and read through Knowledgebase semantics. A space Owner on app-api, or
an open-api credential holding the exact `knowledge.platform.manage` scope, can
also discover registered implementations, list the space's configured
bindings, and switch the space to another tested implementation. Credential
creation, rotation, revocation, and raw binding administration remain on the
backend-api authority.

## Drive-First Upload And Provider Synchronization

All uploaded files are written to SDKWork Drive first. The Drive node id is
then submitted through the Knowledgebase Drive-import operation, which creates
the provider-neutral source, document, version, and ingestion job and extracts
the text into local chunks. After that succeeds, the API checks whether the
space is external and has an active binding with a tested `Ingest` capability.
Only then does it call `KnowledgeEngine::sync_document` with the extracted text
and Drive checksum. A successful sync persists the Provider implementation id
and remote document id in the source metadata; the Drive-backed original
remains authoritative.

At adapter tier, Dify declares `Ingest` through
`POST /v1/datasets/{dataset_id}/document/create-by-text`. RAGFlow declares
`Ingest` through the two-step JSON API: create an empty document with
`POST /api/v1/datasets/{dataset_id}/documents?type=empty`, then add the extracted
text with `POST /api/v1/datasets/{dataset_id}/documents/{document_id}/chunks`.
Adapters that do not have a safe Provider-side text-ingestion API (or require native embeddings /
multipart uploads such as Chroma, Qdrant, or Weaviate) keep `Ingest` disabled
and return `Unsupported`; their uploads still persist safely in Drive and the
provider-neutral local index. This is capability-gated behavior, not a silent
sync claim.

## Verification

- `cargo test -p sdkwork-knowledgebase-engine-aliyun -p sdkwork-knowledgebase-engine-volcengine -p sdkwork-knowledgebase-engine-tencentcloud -p sdkwork-knowledgebase-engine-huaweicloud`
- `node tools/check_external_knowledge_engine_catalog.mjs`
- `node tools/check_knowledge_engine_spi_standard.mjs`
- `node ../sdkwork-specs/tools/check-api-operation-patterns.mjs --workspace .`

Live vendor credentials, pinned production endpoints, load/SLO, outage recovery,
licensing, and security/privacy evidence remain required before promoting any of
these adapters from `adapter` to `production` tier.
