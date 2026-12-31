# sdkwork-knowledgebase-app-sdk

Domain: intelligence
Capability: knowledgebase
Package type: sdk-family
Status: standardized

This README is the SDKWork module entrypoint for `sdkwork-knowledgebase-app-sdk`. The machine-readable component contract is `specs/component.spec.json`; canonical standards are under `../../../sdkwork-specs/`.

## Public API

- `.`

## Required SDK Surface

- `SdkworkKnowledgebaseAppClient`

## Configuration

Configuration keys, runtime entrypoints, and integration contracts are declared in `specs/component.spec.json`. Shared modules must receive configuration through typed bootstrap or service boundaries rather than reading host-local environment state directly.

## SaaS/Private/Local Behavior

This component follows the deployment and runtime rules referenced by its `canonicalSpecs` entries. SaaS, private, and local behavior must stay compatible with the relevant SDKWork specs before implementation changes are made.

## Security

Do not add secrets, live tokens, manual auth headers, or app-local credential handling to this module. Protected API and SDK access must use the generated SDK or approved service boundary declared in the component contract.

## Extension Points

Extension points are limited to public exports, runtime entrypoints, SDK clients, events, and config keys declared in `specs/component.spec.json`.

## Verification

- `node sdks/standardize-knowledgebase-sdk-family.mjs --check`
- `node sdks/test/verify-sdk-ownership-boundaries.test.mjs`
- `powershell -ExecutionPolicy Bypass -File tools/verify_openapi_operation_ids.ps1`

## Owner And Status

Owner and lifecycle status are tracked in `specs/component.spec.json`. Update that contract before changing public integration behavior.

<!-- sdkwork:sdk-docs:start -->
<!-- sdkwork-docs:hash=5b5b96a073072d3083fd9464abdef566aebd56b6e7d5c8c03900627fbba2b9da template=1 -->
## SDK Capability Reference (Generated)

> Generated from `sdk-manifest.json`, `specs/component.spec.json`, and the family OpenAPI contract by `sdkwork-specs/tools/sync-sdk-docs.mjs`. Do not edit this block by hand; run the sync command after regenerating the SDK.

### Contract

| Fact | Value |
| --- | --- |
| Title | SDKWork Knowledgebase App API SDK |
| SDK family | `sdkwork-knowledgebase-app-sdk` |
| SDK owner | `sdkwork-knowledgebase` |
| API authority | `sdkwork-knowledgebase-app-api` |
| Surface | `app-api` |
| API prefix | `/app/v3/api` |
| Protocol | `http-openapi` |
| Auth | anonymous, dual-token |
| Primary client | `SdkworkKnowledgebaseAppClient` |
| License | `AGPL-3.0-or-later` |

### Resource Operations

| Resource | Action | HTTP | Auth | Call path | Summary |
| --- | --- | --- | --- | --- | --- |
| `knowledge.groupLaunches` | `consume` | `POST /app/v3/api/knowledge/group_launches/consume` | dual-token | `knowledge.groupLaunches.consume` | Consume a group knowledgebase launch ticket |
| `knowledge.spaces` | `list` | `GET /app/v3/api/knowledge/spaces` | dual-token | `knowledge.spaces.list` | List knowledge spaces |
| `knowledge.spaces` | `create` | `POST /app/v3/api/knowledge/spaces` | dual-token | `knowledge.spaces.create` | Create a knowledge space |
| `knowledge.spaces` | `retrieve` | `GET /app/v3/api/knowledge/spaces/{spaceId}` | dual-token | `knowledge.spaces.retrieve` | Retrieve a knowledge space |
| `knowledge.spaces` | `update` | `PATCH /app/v3/api/knowledge/spaces/{spaceId}` | dual-token | `knowledge.spaces.update` | Update a knowledge space |
| `knowledge.spaces` | `delete` | `DELETE /app/v3/api/knowledge/spaces/{spaceId}` | dual-token | `knowledge.spaces.delete` | Delete a knowledge space |
| `knowledge.driveImports` | `create` | `POST /app/v3/api/knowledge/drive_imports` | dual-token | `knowledge.driveImports.create` | Import a drive object into knowledgebase |
| `knowledge.gitImports` | `create` | `POST /app/v3/api/knowledge/git_imports` | dual-token | `knowledge.gitImports.create` | Import a Git repository into knowledgebase |
| `knowledge.ingests` | `create` | `POST /app/v3/api/knowledge/ingests` | dual-token | `knowledge.ingests.create` | Create an ingestion job |
| `knowledge.ingests` | `retrieve` | `GET /app/v3/api/knowledge/ingests/{ingestId}` | dual-token | `knowledge.ingests.retrieve` | Retrieve an ingestion job |
| `knowledge.documents` | `list` | `GET /app/v3/api/knowledge/documents` | dual-token | `knowledge.documents.list` | List knowledge documents |
| `knowledge.documents` | `create` | `POST /app/v3/api/knowledge/documents` | dual-token | `knowledge.documents.create` | Create a knowledge document |
| `knowledge.documents` | `retrieve` | `GET /app/v3/api/knowledge/documents/{documentId}` | dual-token | `knowledge.documents.retrieve` | Retrieve a knowledge document |
| `knowledge.documents` | `update` | `PATCH /app/v3/api/knowledge/documents/{documentId}` | dual-token | `knowledge.documents.update` | Update a knowledge document |
| `knowledge.documents` | `delete` | `DELETE /app/v3/api/knowledge/documents/{documentId}` | dual-token | `knowledge.documents.delete` | Delete a knowledge document |
| `knowledge.documents.content` | `list` | `GET /app/v3/api/knowledge/documents/{documentId}/content` | dual-token | `knowledge.documents.content.list` | Retrieve authoritative knowledge document content |
| `knowledge.documents.versions` | `list` | `GET /app/v3/api/knowledge/documents/{documentId}/versions` | dual-token | `knowledge.documents.versions.list` | List document versions |
| `knowledge.documents.versions` | `create` | `POST /app/v3/api/knowledge/documents/{documentId}/versions` | dual-token | `knowledge.documents.versions.create` | Create a document version |
| `knowledge.okf.concepts` | `list` | `GET /app/v3/api/knowledge/okf/concepts` | dual-token | `knowledge.okf.concepts.list` | List OKF concepts |
| `knowledge.okf.concepts` | `retrieve` | `GET /app/v3/api/knowledge/okf/concepts/{conceptId}` | dual-token | `knowledge.okf.concepts.retrieve` | Retrieve an OKF concept |
| `knowledge.okf.concepts` | `delete` | `DELETE /app/v3/api/knowledge/okf/concepts/{conceptId}` | dual-token | `knowledge.okf.concepts.delete` | Delete an OKF concept |
| `knowledge.okf.concepts.revisions` | `list` | `GET /app/v3/api/knowledge/okf/concepts/{conceptId}/revisions` | dual-token | `knowledge.okf.concepts.revisions.list` | List OKF concept revisions |
| `knowledge.okf.bundle.index` | `retrieve` | `GET /app/v3/api/knowledge/okf/index` | dual-token | `knowledge.okf.bundle.index.retrieve` | Retrieve the OKF bundle index |
| `knowledge.okf.bundle.log` | `retrieve` | `GET /app/v3/api/knowledge/okf/log` | dual-token | `knowledge.okf.bundle.log.retrieve` | Retrieve the OKF bundle log |
| `knowledge.okf.bundle.profile` | `retrieve` | `GET /app/v3/api/knowledge/okf/profile` | dual-token | `knowledge.okf.bundle.profile.retrieve` | Retrieve the OKF bundle profile |
| `knowledge.okf.queries` | `create` | `POST /app/v3/api/knowledge/okf/queries` | dual-token | `knowledge.okf.queries.create` | Create an OKF query |
| `knowledge.okf.queries` | `fileAnswer` | `POST /app/v3/api/knowledge/okf/queries/{queryId}/file_answer` | dual-token | `knowledge.okf.queries.fileAnswer` | File an answer for an OKF query |
| `knowledge.okf.contextPacks` | `create` | `POST /app/v3/api/knowledge/okf/context_packs` | dual-token | `knowledge.okf.contextPacks.create` | Create an OKF context pack |
| `knowledge.spaces.browser` | `list` | `GET /app/v3/api/knowledge/spaces/{spaceId}/browser` | dual-token | `knowledge.spaces.browser.list` | List knowledge browser view |
| `knowledge.retrievals` | `create` | `POST /app/v3/api/knowledge/retrievals` | dual-token | `knowledge.retrievals.create` | Create a knowledge retrieval |
| `knowledge.retrievals` | `retrieve` | `GET /app/v3/api/knowledge/retrievals/{retrievalId}` | dual-token | `knowledge.retrievals.retrieve` | Retrieve a knowledge retrieval result |
| `knowledge.contextPacks` | `create` | `POST /app/v3/api/knowledge/context_packs` | dual-token | `knowledge.contextPacks.create` | Create a knowledge context pack |
| `knowledge.agentProfiles` | `create` | `POST /app/v3/api/knowledge/agent_profiles` | dual-token | `knowledge.agentProfiles.create` | Create a knowledge agent profile |
| `knowledge.agentProfiles` | `retrieve` | `GET /app/v3/api/knowledge/agent_profiles/{profileId}` | dual-token | `knowledge.agentProfiles.retrieve` | Retrieve a knowledge agent profile |
| `knowledge.agentProfiles` | `update` | `PATCH /app/v3/api/knowledge/agent_profiles/{profileId}` | dual-token | `knowledge.agentProfiles.update` | Update a knowledge agent profile |
| `knowledge.agentProfiles` | `delete` | `DELETE /app/v3/api/knowledge/agent_profiles/{profileId}` | dual-token | `knowledge.agentProfiles.delete` | Delete a knowledge agent profile |
| `knowledge.agentProfiles.bindings` | `list` | `GET /app/v3/api/knowledge/agent_profiles/{profileId}/bindings` | dual-token | `knowledge.agentProfiles.bindings.list` | List agent profile bindings |
| `knowledge.agentProfiles.bindings` | `create` | `POST /app/v3/api/knowledge/agent_profiles/{profileId}/bindings` | dual-token | `knowledge.agentProfiles.bindings.create` | Create an agent profile binding |
| `knowledge.agentProfiles.bindings` | `update` | `PATCH /app/v3/api/knowledge/agent_profiles/{profileId}/bindings/{bindingId}` | dual-token | `knowledge.agentProfiles.bindings.update` | Update an agent profile binding |
| `knowledge.agentProfiles.bindings` | `delete` | `DELETE /app/v3/api/knowledge/agent_profiles/{profileId}/bindings/{bindingId}` | dual-token | `knowledge.agentProfiles.bindings.delete` | Delete an agent profile binding |
| `knowledge.agentProfiles.retrievalPreview` | `create` | `POST /app/v3/api/knowledge/agent_profiles/{profileId}/retrieval_preview` | dual-token | `knowledge.agentProfiles.retrievalPreview.create` | Preview retrieval for an agent profile |
| `knowledge.agentProfiles.chat` | `create` | `POST /app/v3/api/knowledge/agent_profiles/{profileId}/chat` | dual-token | `knowledge.agentProfiles.chat.create` | Chat with a knowledge-backed agent profile |
| `knowledge.spaces.contextBindings` | `list` | `GET /app/v3/api/knowledge/spaces/{spaceId}/context_bindings` | dual-token | `knowledge.spaces.contextBindings.list` | List knowledge space context bindings |
| `knowledge.spaces.contextBindings` | `create` | `POST /app/v3/api/knowledge/spaces/{spaceId}/context_bindings` | dual-token | `knowledge.spaces.contextBindings.create` | Create a knowledge space context binding |
| `knowledge.spaces.members` | `list` | `GET /app/v3/api/knowledge/spaces/{spaceId}/members` | dual-token | `knowledge.spaces.members.list` | List knowledge space members |
| `knowledge.spaces.members` | `create` | `POST /app/v3/api/knowledge/spaces/{spaceId}/members` | dual-token | `knowledge.spaces.members.create` | Grant knowledge space member access |
| `knowledge.spaces.members` | `delete` | `DELETE /app/v3/api/knowledge/spaces/{spaceId}/members` | dual-token | `knowledge.spaces.members.delete` | Revoke knowledge space member access |
| `knowledge.contextBindings` | `retrieve` | `GET /app/v3/api/knowledge/context_bindings/{bindingId}` | dual-token | `knowledge.contextBindings.retrieve` | Retrieve a knowledge space context binding |
| `knowledge.contextBindings` | `update` | `PATCH /app/v3/api/knowledge/context_bindings/{bindingId}` | dual-token | `knowledge.contextBindings.update` | Update a knowledge space context binding |
| `knowledge.contextBindings` | `delete` | `DELETE /app/v3/api/knowledge/context_bindings/{bindingId}` | dual-token | `knowledge.contextBindings.delete` | Delete a knowledge space context binding |
| `knowledge.okf.concepts` | `update` | `PUT /app/v3/api/knowledge/okf/concepts/upsert` | dual-token | `knowledge.okf.concepts.update` | Upsert an OKF concept revision |
| `knowledge.okf.bundle.export` | `create` | `POST /app/v3/api/knowledge/okf/exports` | dual-token | `knowledge.okf.bundle.export.create` | Create an OKF bundle export |
| `knowledge.okf.bundle.export` | `retrieve` | `GET /app/v3/api/knowledge/okf/exports/{exportId}` | dual-token | `knowledge.okf.bundle.export.retrieve` | Retrieve an OKF bundle export |
| `knowledge.okf.bundle.import` | `create` | `POST /app/v3/api/knowledge/okf/imports` | dual-token | `knowledge.okf.bundle.import.create` | Import an OKF bundle from drive staging |
| `knowledge.okf.lintRuns` | `create` | `POST /app/v3/api/knowledge/okf/lint_runs` | dual-token | `knowledge.okf.lintRuns.create` | Create an OKF bundle lint run |
| `knowledge.wechat.officialAccounts` | `list` | `GET /app/v3/api/knowledge/wechat/official_accounts` | dual-token | `knowledge.wechat.officialAccounts.list` | List WeChat official accounts |
| `knowledge.wechat.officialAccounts` | `update` | `PUT /app/v3/api/knowledge/wechat/official_accounts` | dual-token | `knowledge.wechat.officialAccounts.update` | Replace WeChat official accounts |
| `knowledge.wechat.officialAccounts.fanTags` | `list` | `GET /app/v3/api/knowledge/wechat/official_accounts/{accountId}/fan_tags` | dual-token | `knowledge.wechat.officialAccounts.fanTags.list` | List WeChat official account fan tags |
| `knowledge.wechat.applets` | `list` | `GET /app/v3/api/knowledge/wechat/applets` | dual-token | `knowledge.wechat.applets.list` | List WeChat applets |
| `knowledge.wechat.applets` | `update` | `PUT /app/v3/api/knowledge/wechat/applets` | dual-token | `knowledge.wechat.applets.update` | Replace WeChat applets |
| `knowledge.wechat.articles` | `publish` | `POST /app/v3/api/knowledge/wechat/articles/publish` | dual-token | `knowledge.wechat.articles.publish` | Publish WeChat articles |
| `knowledge.wechat.articles` | `preview` | `POST /app/v3/api/knowledge/wechat/articles/preview` | dual-token | `knowledge.wechat.articles.preview` | Preview WeChat articles |
| `knowledge.wechat.callback` | `verify` | `GET /app/v3/api/knowledge/wechat/callback` | anonymous | `knowledge.wechat.callback.verify` | Verify a WeChat server callback URL |
| `knowledge.wechat.callback` | `receive` | `POST /app/v3/api/knowledge/wechat/callback` | anonymous | `knowledge.wechat.callback.receive` | Receive a WeChat encrypted server callback message |
| `knowledge.gitSyncs` | `create` | `POST /app/v3/api/knowledge/git_syncs` | dual-token | `knowledge.gitSyncs.create` | Sync knowledge space documents to a Git repository |
| `knowledge.market.listings` | `list` | `GET /app/v3/api/knowledge/market/listings` | dual-token | `knowledge.market.listings.list` | List knowledge market catalog listings |
| `knowledge.market.subscriptions` | `create` | `POST /app/v3/api/knowledge/market/subscriptions` | dual-token | `knowledge.market.subscriptions.create` | Subscribe to a knowledge market listing |
| `knowledge.market.subscriptions` | `delete` | `DELETE /app/v3/api/knowledge/market/subscriptions/{listingId}` | dual-token | `knowledge.market.subscriptions.delete` | Unsubscribe from a knowledge market listing |
| `knowledge.mediaTasks` | `create` | `POST /app/v3/api/knowledge/media_tasks` | dual-token | `knowledge.mediaTasks.create` | Create a knowledge media task (image generation or speech-to-text) |
| `knowledge.wikiPublications` | `retrieve` | `GET /app/v3/api/knowledge/spaces/{spaceId}/wiki_publication` | dual-token | `knowledge.wikiPublications.retrieve` | Retrieve Wiki publication |
| `knowledge.wikiPublications` | `activate` | `POST /app/v3/api/knowledge/spaces/{spaceId}/wiki_publication/activate` | dual-token | `knowledge.wikiPublications.activate` | Activate Wiki publication |
| `knowledge.wikiPublications` | `pause` | `POST /app/v3/api/knowledge/spaces/{spaceId}/wiki_publication/pause` | dual-token | `knowledge.wikiPublications.pause` | Pause Wiki publication |
| `knowledge.wikiSourceFiles` | `publish` | `POST /app/v3/api/knowledge/spaces/{spaceId}/wiki_source_files/{sourceFileUuid}/publish` | dual-token | `knowledge.wikiSourceFiles.publish` | Publish Wiki source file |
| `knowledge.wikiSourceFiles` | `unpublish` | `POST /app/v3/api/knowledge/spaces/{spaceId}/wiki_source_files/{sourceFileUuid}/unpublish` | dual-token | `knowledge.wikiSourceFiles.unpublish` | Unpublish Wiki source file |
| `knowledge.wikiSourceFiles.visibility` | `update` | `PATCH /app/v3/api/knowledge/spaces/{spaceId}/wiki_source_files/{sourceFileUuid}/visibility` | dual-token | `knowledge.wikiSourceFiles.visibility.update` | Change Wiki source file visibility |
| `knowledge.wikiSourceFiles` | `list` | `GET /app/v3/api/knowledge/spaces/{spaceId}/wiki_source_files` | dual-token | `knowledge.wikiSourceFiles.list` | List Wiki source files |
| `knowledge.providerCatalog` | `retrieve` | `GET /app/v3/api/knowledge/provider_catalog` | dual-token | `knowledge.providerCatalog.retrieve` | List registered Provider implementations for space owners |
| `knowledge.spaces.providerBindings` | `list` | `GET /app/v3/api/knowledge/spaces/{spaceId}/provider_bindings` | dual-token | `knowledge.spaces.providerBindings.list` | List configured Provider bindings for a knowledge space |
| `knowledge.spaces.provider` | `update` | `PUT /app/v3/api/knowledge/spaces/{spaceId}/provider` | dual-token | `knowledge.spaces.provider.update` | Switch the Provider implementation of a knowledge space |
| `knowledge.spaceCategories` | `list` | `GET /app/v3/api/knowledge/space_categories` | dual-token | `knowledge.spaceCategories.list` | List knowledge space categories |
| `knowledge.spaceCategories` | `create` | `POST /app/v3/api/knowledge/space_categories` | dual-token | `knowledge.spaceCategories.create` | Create a knowledge space category |
| `knowledge.spaceCategories` | `retrieve` | `GET /app/v3/api/knowledge/space_categories/{categoryId}` | dual-token | `knowledge.spaceCategories.retrieve` | Retrieve a knowledge space category |
| `knowledge.spaceCategories` | `update` | `PATCH /app/v3/api/knowledge/space_categories/{categoryId}` | dual-token | `knowledge.spaceCategories.update` | Update a knowledge space category |
| `knowledge.spaceCategories` | `delete` | `DELETE /app/v3/api/knowledge/space_categories/{categoryId}` | dual-token | `knowledge.spaceCategories.delete` | Delete a knowledge space category |

### Language Packages

| Language | Package | Install | Workspace | Status |
| --- | --- | --- | --- | --- |
| TypeScript | `@sdkwork/knowledgebase-app-sdk` | `npm install @sdkwork/knowledgebase-app-sdk` | `sdkwork-knowledgebase-app-sdk-typescript` | materialized |
| Rust | `sdkwork-knowledgebase-app-sdk` | `cargo add sdkwork-knowledgebase-app-sdk` | `sdkwork-knowledgebase-app-sdk-rust` | materialized |
| Flutter | `sdkwork_knowledgebase_app_sdk` | `flutter pub add sdkwork_knowledgebase_app_sdk` | `sdkwork-knowledgebase-app-sdk-flutter` | materialized |

### Dependency SDKs

| Dependency workspace | Role | API authority | API prefix | Packages |
| --- | --- | --- | --- | --- |
| `sdkwork-iam-app-sdk` | appbase-identity-and-session-capability | `sdkwork-iam-app-api` | `/app/v3/api` | go: github.com/sdkwork/sdkwork-iam-app-sdk; java: com.sdkwork:sdkwork-iam-app-sdk; python: sdkwork-iam-app-sdk; rust: sdkwork-iam-app-sdk; typescript: @sdkwo... |
| `sdkwork-drive-app-sdk` | drive-file-and-media-capability | `sdkwork-drive.app` | `/app/v3/api` | go: github.com/sdkwork/sdkwork-drive-app-sdk; java: com.sdkwork:sdkwork-drive-app-sdk; python: sdkwork-drive-app-sdk; rust: sdkwork-drive-app-sdk; typescript... |
| `sdkwork-memory-app-sdk` | memory-context-capability | `sdkwork-memory.app` | `/app/v3/api` | go: github.com/sdkwork/sdkwork-memory-app-sdk; java: com.sdkwork:sdkwork-memory-app-sdk; python: sdkwork-memory-app-sdk; rust: sdkwork-memory-app-sdk; typesc... |

### Agent And Machine Entrypoints

- [AGENTS.md](AGENTS.md) — agent integration guide
- [sdk-capabilities.json](sdk-capabilities.json) — machine-readable capability index
- [knowledgebase-app-sdk-integration/SKILL.md](skills/knowledgebase-app-sdk-integration/SKILL.md) — integration skill (declared in [skills/README.md](skills/README.md))
- Generated language READMEs: `sdkwork-knowledgebase-app-sdk-typescript/generated/server-openapi/README.md`, `sdkwork-knowledgebase-app-sdk-rust/generated/server-openapi/README.md`, `sdkwork-knowledgebase-app-sdk-flutter/generated/server-openapi/README.md`

### Regenerate And Verify

Run from the repository root:

```bash
node ../sdkwork-specs/tools/sync-sdk-docs.mjs --repo .
node ../sdkwork-specs/tools/check-sdk-docs-standard.mjs --repo .
```

### License

`AGPL-3.0-or-later` — see repository [LICENSE](../../LICENSE).
<!-- sdkwork:sdk-docs:end -->
