# sdkwork-knowledgebase-sdk

Domain: intelligence
Capability: knowledgebase
Package type: sdk-family
Status: standardized

This README is the SDKWork module entrypoint for `sdkwork-knowledgebase-sdk`. The machine-readable component contract is `specs/component.spec.json`; canonical standards are under `../../../sdkwork-specs/`.

## Public API

- Open API authority: `sdkwork-knowledgebase-open-api`
- Open API prefix: `/knowledge/v3/api`
- Generated TypeScript package: `@sdkwork/knowledgebase-sdk`

## Required SDK Surface

- `SdkworkKnowledgebaseClient`

## Configuration

Protected open-api consumers must use an open-api credential provider matching the declared auth mode (`api-key`, `oauth`, or `open-api-flexible`) for this SDK family. They must not reuse app login TokenManager credentials or assemble manual credential headers in feature code.

## Security

Do not add secrets, live tokens, manual auth headers, or app-local credential handling to this module. Protected open-api access must use generated SDK credential infrastructure or an approved service boundary declared in the component contract.

## Extension Points

Extension points are limited to public exports, runtime entrypoints, SDK clients, events, and config keys declared in `specs/component.spec.json`.

## Verification

- `node sdks/standardize-knowledgebase-sdk-family.mjs --check`
- `node sdks/test/verify-sdk-ownership-boundaries.test.mjs`

## Owner And Status

Owner and lifecycle status are tracked in `specs/component.spec.json`. Update that contract before changing public integration behavior.

<!-- sdkwork:sdk-docs:start -->
<!-- sdkwork-docs:hash=af43456b3e451bcf73d1187e2953721e27976ff3db3f3aabc4402ae0f050d264 template=1 -->
## SDK Capability Reference (Generated)

> Generated from `sdk-manifest.json`, `specs/component.spec.json`, and the family OpenAPI contract by `sdkwork-specs/tools/sync-sdk-docs.mjs`. Do not edit this block by hand; run the sync command after regenerating the SDK.

### Contract

| Fact | Value |
| --- | --- |
| Title | SDKWork Knowledgebase Open API SDK |
| SDK family | `sdkwork-knowledgebase-sdk` |
| SDK owner | `sdkwork-knowledgebase` |
| API authority | `sdkwork-knowledgebase-open-api` |
| Surface | `open-api` |
| API prefix | `/knowledge/v3/api` |
| Protocol | `http-openapi` |
| Auth | api-key, open-api-flexible |
| Primary client | `SdkworkKnowledgebaseOpenClient` |
| License | `AGPL-3.0-or-later` |

### Resource Operations

| Resource | Action | HTTP | Auth | Call path | Summary |
| --- | --- | --- | --- | --- | --- |
| `knowledge.retrievals` | `create` | `POST /knowledge/v3/api/retrievals` | api-key | `knowledge.retrievals.create` | Create a knowledge retrieval |
| `knowledge.retrievals` | `retrieve` | `GET /knowledge/v3/api/retrievals/{retrievalId}` | api-key | `knowledge.retrievals.retrieve` | Retrieve a knowledge retrieval result |
| `knowledge.contextPacks` | `create` | `POST /knowledge/v3/api/context_packs` | api-key | `knowledge.contextPacks.create` | Create a knowledge context pack |
| `knowledge.ingests` | `create` | `POST /knowledge/v3/api/ingests` | api-key | `knowledge.ingests.create` | Create an ingestion job |
| `knowledge.ingests` | `retrieve` | `GET /knowledge/v3/api/ingests/{ingestId}` | api-key | `knowledge.ingests.retrieve` | Retrieve an ingestion job |
| `knowledge.documents` | `list` | `GET /knowledge/v3/api/documents` | api-key | `knowledge.documents.list` | List knowledge documents |
| `knowledge.documents` | `retrieve` | `GET /knowledge/v3/api/documents/{documentId}` | api-key | `knowledge.documents.retrieve` | Retrieve a knowledge document |
| `knowledge.documents.content` | `list` | `GET /knowledge/v3/api/documents/{documentId}/content` | api-key | `knowledge.documents.content.list` | Retrieve authoritative knowledge document content |
| `knowledge.documents.versions` | `list` | `GET /knowledge/v3/api/documents/{documentId}/versions` | api-key | `knowledge.documents.versions.list` | List document versions |
| `knowledge.spaces` | `list` | `GET /knowledge/v3/api/spaces` | api-key | `knowledge.spaces.list` | List knowledge spaces |
| `knowledge.spaces` | `retrieve` | `GET /knowledge/v3/api/spaces/{spaceId}` | api-key | `knowledge.spaces.retrieve` | Retrieve a knowledge space |
| `knowledge.spaces.browser` | `list` | `GET /knowledge/v3/api/spaces/{spaceId}/browser` | api-key | `knowledge.spaces.browser.list` | List knowledge browser view |
| `knowledge.providerCatalog` | `retrieve` | `GET /knowledge/v3/api/provider_catalog` | api-key | `knowledge.providerCatalog.retrieve` | List registered Provider implementations for space owners |
| `knowledge.spaces.providerBindings` | `list` | `GET /knowledge/v3/api/spaces/{spaceId}/provider_bindings` | api-key | `knowledge.spaces.providerBindings.list` | List configured Provider bindings for a knowledge space |
| `knowledge.spaces.provider` | `update` | `PUT /knowledge/v3/api/spaces/{spaceId}/provider` | api-key | `knowledge.spaces.provider.update` | Switch the Provider implementation of a knowledge space |
| `knowledge.mcp` | `invoke` | `POST /knowledge/v3/api/mcp` | open-api-flexible | `knowledge.mcp.invoke` | Invoke Knowledgebase MCP server |

### Language Packages

| Language | Package | Install | Workspace | Status |
| --- | --- | --- | --- | --- |
| TypeScript | `@sdkwork/knowledgebase-sdk` | `npm install @sdkwork/knowledgebase-sdk` | `sdkwork-knowledgebase-sdk-typescript` | materialized |

### Dependency SDKs

No dependency SDKs declared (`sdkDependencies: []`).

### Agent And Machine Entrypoints

- [AGENTS.md](AGENTS.md) — agent integration guide
- [sdk-capabilities.json](sdk-capabilities.json) — machine-readable capability index
- [knowledgebase-sdk-integration/SKILL.md](skills/knowledgebase-sdk-integration/SKILL.md) — integration skill (declared in [skills/README.md](skills/README.md))
- Generated language READMEs: `sdkwork-knowledgebase-sdk-typescript/generated/server-openapi/README.md`

### Regenerate And Verify

Run from the repository root:

```bash
node ../sdkwork-specs/tools/sync-sdk-docs.mjs --repo .
node ../sdkwork-specs/tools/check-sdk-docs-standard.mjs --repo .
```

### License

`AGPL-3.0-or-later` — see repository [LICENSE](../../LICENSE).
<!-- sdkwork:sdk-docs:end -->
