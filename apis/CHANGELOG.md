# SDKWork Knowledgebase API Changelog

## 2026-12-27 — Knowledge space content categories

- **Content category on knowledge spaces**: `KnowledgeSpace`, `spaces.create`,
  and `spaces.update` now carry `category` (`general`, `news`, `article`, `blog`,
  `report`, `academic`, `copywriting`, `documentation`, `guide`, `faq`, `policy`,
  `note`, `novel`, `book`, `script`, `poetry`; defaults to `general`).
  `spaces.list` accepts an optional `category` filter on the app-api and open-api
  surfaces so automation, Skills, and MCP can resolve the matching knowledge base
  without a concrete space id.
- **Automation / Skills / MCP selection**: when a caller omits `spaceId`,
  `knowledge-article-writing` and MCP `knowledge.documents.ingest` resolve the
  newest accessible space in the requested category (Skills default to
  `article`); MCP `knowledge.spaces.list` exposes the same category filter.
- The app/open/backend SDK families were regenerated with the new enum and
  fields; existing operations keep their names and envelopes.

## 2026-12-16 — Backend-api space creation

- **Backend-api `spaces.create`** (`POST /backend/v3/api/knowledge/spaces`):
  enterprise administrators can now create a knowledge space directly on
  the backend-admin surface instead of only listing spaces. The write tier
  accepts `knowledge.spaces.write` or `knowledge.platform.manage`; the
  server stamps the new space into the caller's organization lane, records
  the authenticated operator as creator/owner, and persists the declared
  `scope` (personal/team/public/enterprise). The backend SDK family was
  regenerated (`operationCount` 52 → 53); no existing operation changed.

## Pre-release contract alignment (2026-11)

Corrections applied before first launch; no published SDK consumer migration is required.

- **App-api authorization tiers** (PERMISSION_STANDARD_SPEC §Surface Authorization
  Tiers): app-api is a first-party consumer surface (tier 0–2). All
  `x-sdkwork-permission` declarations on `/app/v3/api` operations were removed —
  the Rust route manifest already enforced none, and access is decided by the
  service layer's space/document ownership and member ACLs. Backend-api keeps
  `knowledge.platform.manage`; open-api keeps its per-operation OAuth-style scopes.
- **Open-api scopes are enforced**: `retrievals.create`, `contextPacks.create`, and
  `ingests.create` now declare their scope in the runtime route manifest, matching
  the contract (`knowledge.retrievals.write`, `knowledge.context_packs.write`,
  `knowledge.ingests.write`). API keys must carry the documented scope.
- **Actor identity is credential-owned**: `actorId` was removed from the
  `KnowledgeRetrievalRequest`, `KnowledgeContextPackRequest`, and
  `KnowledgeAgentChatRequest` schemas, and the runtime always overwrites it from the
  authenticated principal. `OkfConceptUpsertRequest.actor` is likewise no longer
  advertised; the authenticated actor is authoritative.
- **Create status alignment**: `documents.versions.create`,
  `spaces.contextBindings.create`, `agentProfiles.bindings.create`,
  `agentProfiles.retrievalPreview.create`, `agentProfiles.chat.create`, and
  `spaces.members.create` return the contract's `201` instead of `200`.
- **OperationId alignment**: `GET /backend/v3/api/knowledge/group_launch_capability`
  is `group.launch.list` in the contract, the route manifest, and the runtime.
- **Rate-limit tiers** use canonical `sdkwork_web_contract::RateLimitTier` values
  (`auth-critical`, `standard`); the invalid `write-heavy`/`read` values were
  removed.
- **WeChat publish idempotency and outcomes**: `wechat.articles.publish` accepts an
  optional caller-supplied `idempotencyKey` (at most 128 characters) and
  `KnowledgeWechatOperationResult` carries per-account `outcomes`
  (`accepted` / `duplicate` / `failed`). A multi-account publish that partially
  fails returns `status: "partial"` with the successful and failed accounts
  listed, and a retry with the same key skips accounts that already published
  instead of duplicating them.

## App API (`/app/v3/api`)

### 0.1.0 (Phase 0 MVP)

Initial API surface for the SDKWork Knowledgebase App API.

**Spaces**
- `POST /app/v3/api/knowledge/spaces` — `spaces.create`
- `GET /app/v3/api/knowledge/spaces/{spaceId}` — `spaces.retrieve`
- `PATCH /app/v3/api/knowledge/spaces/{spaceId}` — `spaces.update`
- `DELETE /app/v3/api/knowledge/spaces/{spaceId}` — `spaces.delete`

**Space Members**
- `GET /app/v3/api/knowledge/spaces/{spaceId}/members` — `spaces.members.list`
- `POST /app/v3/api/knowledge/spaces/{spaceId}/members` — `spaces.members.create`
- `DELETE /app/v3/api/knowledge/spaces/{spaceId}/members` — `spaces.members.delete`

**Documents**
- `GET /app/v3/api/knowledge/documents?space_id={space_id}` — `documents.list`
- `POST /app/v3/api/knowledge/documents` — `documents.create`
- `GET /app/v3/api/knowledge/documents/{documentId}` — `documents.retrieve`
- `PATCH /app/v3/api/knowledge/documents/{documentId}` — `documents.update`
- `DELETE /app/v3/api/knowledge/documents/{documentId}` — `documents.delete`
- `GET /app/v3/api/knowledge/documents/{documentId}/content` — `documents.content.list`
- `GET /app/v3/api/knowledge/documents/{documentId}/versions` — `documents.versions.list`
- `POST /app/v3/api/knowledge/documents/{documentId}/versions` — `documents.versions.create`

**Ingestion**
- `POST /app/v3/api/knowledge/ingests` — `ingests.create`
- `GET /app/v3/api/knowledge/ingests/{ingestId}` — `ingests.retrieve`
- `POST /app/v3/api/knowledge/drive_imports` — `driveImports.create`
- `POST /app/v3/api/knowledge/git_imports` — `gitImports.create`
- `POST /app/v3/api/knowledge/git_syncs` — `gitSyncs.create`

**OKF (Open Knowledge Format)**
- `GET /app/v3/api/knowledge/okf/concepts?space_id={space_id}` — `okf.concepts.list`
- `PUT /app/v3/api/knowledge/okf/concepts/upsert` — `okf.concepts.update`
- `GET /app/v3/api/knowledge/okf/concepts/{conceptId}` — `okf.concepts.retrieve`
- `DELETE /app/v3/api/knowledge/okf/concepts/{conceptId}` — `okf.concepts.delete`
- `GET /app/v3/api/knowledge/okf/concepts/{conceptId}/revisions` — `okf.concepts.revisions.list`
- `GET /app/v3/api/knowledge/okf/index` — `okf.bundle.index.retrieve`
- `GET /app/v3/api/knowledge/okf/log` — `okf.bundle.log.retrieve`
- `GET /app/v3/api/knowledge/okf/profile` — `okf.bundle.profile.retrieve`
- `POST /app/v3/api/knowledge/okf/queries` — `okf.queries.create`
- `POST /app/v3/api/knowledge/okf/queries/{queryId}/file_answer` — `okf.queries.fileAnswer`
- `POST /app/v3/api/knowledge/okf/context_packs` — `okf.contextPacks.create`
- `POST /app/v3/api/knowledge/okf/exports` — `okf.bundle.export.create`
- `GET /app/v3/api/knowledge/okf/exports/{exportId}` — `okf.bundle.export.retrieve`
- `POST /app/v3/api/knowledge/okf/imports` — `okf.bundle.import.create`
- `POST /app/v3/api/knowledge/okf/lint_runs` — `okf.lintRuns.create`

**Browser / Navigation**
Browser list response data is `KnowledgeBrowserListData`: standard `items` + `pageInfo`, plus `spaceId`, `driveSpaceId`, resolved `parentId`, `view`, and `pageSize`.
For OKF spaces, `view=files` resolves to `sources/raw` and lists original raw source files; it must not expose the generated `okf/` bundle tree.
For OKF spaces, `view=okf_bundle` resolves to `okf`, and `view=outputs` resolves to `output`.
Clients creating root folders or uploading root files use response `data.parentId` as the Drive parent node id instead of Drive root or a hard-coded logical path.

- `GET /app/v3/api/knowledge/spaces/{spaceId}/browser?view=files` — `spaces.browser.list`

**Retrieval & RAG**
- `POST /app/v3/api/knowledge/retrievals` — `retrievals.create`
- `GET /app/v3/api/knowledge/retrievals/{retrievalId}` — `retrievals.retrieve`
- `POST /app/v3/api/knowledge/context_packs` — `contextPacks.create`

**Agent Profiles**
- `POST /app/v3/api/knowledge/agent_profiles` — `agentProfiles.create`
- `GET /app/v3/api/knowledge/agent_profiles/{profileId}` — `agentProfiles.retrieve`
- `PATCH /app/v3/api/knowledge/agent_profiles/{profileId}` — `agentProfiles.update`
- `DELETE /app/v3/api/knowledge/agent_profiles/{profileId}` — `agentProfiles.delete`
- `GET /app/v3/api/knowledge/agent_profiles/{profileId}/bindings` — `agentProfiles.bindings.list`
- `POST /app/v3/api/knowledge/agent_profiles/{profileId}/bindings` — `agentProfiles.bindings.create`
- `PATCH /app/v3/api/knowledge/agent_profiles/{profileId}/bindings/{bindingId}` — `agentProfiles.bindings.update`
- `DELETE /app/v3/api/knowledge/agent_profiles/{profileId}/bindings/{bindingId}` — `agentProfiles.bindings.delete`
- `POST /app/v3/api/knowledge/agent_profiles/{profileId}/retrieval_preview` — `agentProfiles.retrievalPreview.create`
- `POST /app/v3/api/knowledge/agent_profiles/{profileId}/chat` — `agentProfiles.chat.create`

**Context Bindings**
- `GET /app/v3/api/knowledge/spaces/{spaceId}/context_bindings` — `spaces.contextBindings.list`
- `POST /app/v3/api/knowledge/spaces/{spaceId}/context_bindings` — `spaces.contextBindings.create`
- `GET /app/v3/api/knowledge/context_bindings/{bindingId}` — `contextBindings.retrieve`
- `PATCH /app/v3/api/knowledge/context_bindings/{bindingId}` — `contextBindings.update`
- `DELETE /app/v3/api/knowledge/context_bindings/{bindingId}` — `contextBindings.delete`

**WeChat Integration**
- `GET /app/v3/api/knowledge/wechat/official_accounts` — `wechat.officialAccounts.list`
- `PUT /app/v3/api/knowledge/wechat/official_accounts` — `wechat.officialAccounts.update`
- `GET /app/v3/api/knowledge/wechat/applets` — `wechat.applets.list`
- `PUT /app/v3/api/knowledge/wechat/applets` — `wechat.applets.update`
- `POST /app/v3/api/knowledge/wechat/articles/publish` — `wechat.articles.publish`
- `POST /app/v3/api/knowledge/wechat/articles/preview` — `wechat.articles.preview`

**Market / Commerce**
- `GET /app/v3/api/knowledge/market/listings` — `market.listings.list`
- `POST /app/v3/api/knowledge/market/subscriptions` — `market.subscriptions.create`
- `DELETE /app/v3/api/knowledge/market/subscriptions/{listingId}` — `market.subscriptions.delete`

**Media Tasks**
- `POST /app/v3/api/knowledge/media_tasks` — `mediaTasks.create`

## Backend API (`/backend/v3/api`)

### 0.1.0 (Phase 0 MVP)

Initial backend admin API surface.

### 0.2.0 (Phase 3 — Tenant Status)

Tenant status endpoint for multi-tenant architecture.

**Tenant Status**
- `GET /backend/v3/api/knowledge/tenants/current` — `tenants.current.list`
  - Retrieves the caller's own tenant knowledgebase status.
  - **Security**: Tenant identity is derived from the authenticated principal's
    access token claims (`WebRequestPrincipal.tenant_id()`); the handler fails
    closed with `tenant_id_mismatch` when the principal tenant differs from the
    runtime tenant. No `tenant_id` is accepted in the request body or path
    parameter.
  - Response (SDKWork envelope): `data.item` shaped
    `{ "tenantName": string?, "status": "ACTIVE"|"SUSPENDED"|"ARCHIVED", "spaceCount": "<int64 as string>", "documentCount": "<int64 as string>", "createdAt": string? }`

**Note**: Tenant creation and management is handled by the IAM layer.
Knowledgebase only reports tenant-level statistics derived from the authenticated
principal's token claims.

### Pre-release contract alignment (2026-10)

Corrections applied before first launch; no consumer migration is required.

- **Query parameters are lower_snake_case** (API_SPEC §13): `space_id`,
  `parent_id`, `subject_type`, `subject_id` replace the earlier camelCase
  spellings on `documents.list`, `okf.concepts.list`,
  `spaces/{spaceId}/browser` (`parent_id`), `spaces.members.delete`, and the
  backend `okf.candidates.list`.
- **Int64 wire contract** (API_SPEC §13.6): every snowflake/BIGINT id and byte
  size is serialized as a canonical decimal string (`x-sdkwork-int64-string`),
  in all three surfaces, for both responses and request bodies.
- **Command envelope** (API_SPEC §15.4): backend lifecycle commands
  (`okf.candidates.approve/reject`, `okf.concepts.publish`,
  `okf.bundle.index.rebuild`, `indexes.rebuild`) return `data.accepted`
  (`SdkWorkCommandData`) instead of `data.item`.
- **Small fixed lists** (`wechat` official accounts/applets/fan tags,
  `agents.bindings.list`) return the list envelope (`data.items` +
  `data.pageInfo`, `hasMore: false`) instead of bare arrays.
- **Removed the dead `collection` concept**: `collectionId` no longer appears
  on any document, chunk, index, or retrieval binding schema; the
  `kb_collection` table and its ghost columns were dropped from the baseline
  schema before first launch.

## Open API (`/knowledge/v3/api`)

### 0.1.0 (Phase 0 MVP)

Initial public Open API surface.
