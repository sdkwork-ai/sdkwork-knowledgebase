# REVIEW-20261229 — Backend-Admin Space Detail Read Operations

Module: `sdkwork-knowledgebase` backend-api.
Consumer: `sdkwork-enterprise-admin` `/knowledge-bases` detail dialog.

## Change

Adds the read-only backend-admin operations required by the enterprise console
knowledge-base detail dialog, reusing the existing app-api runtime stores and
organization-lane scoping:

- `spaces.retrieve` — `GET /backend/v3/api/knowledge/spaces/{spaceId}`
  (`KnowledgeSpace` from the caller organization lane; group-managed spaces
  remain excluded by the generic space lookup).
- `spaces.browser.list` — `GET /backend/v3/api/knowledge/spaces/{spaceId}/browser`
  (`KnowledgeBrowserListData`; bounded `files` / `okf_bundle` / `outputs` view
  pages with `parent_id`, `cursor`, `page_size`). The admin read uses the
  organization-lane space lookup without a per-user Drive grant; the browser
  service still resolves the view root and projects Drive nodes.
- `documents.content.list` — `GET /backend/v3/api/knowledge/documents/{documentId}/content`
  (`KnowledgeDocumentContent` authoritative markdown preview).

## Security / Scope

- All three operations are in `KNOWLEDGE_SPACE_READ_OPERATIONS`, accepting
  `knowledge.spaces.read` or `knowledge.platform.manage`.
- Handlers scope the store/runtime with `state.for_organization(...)` from the
  verified credential; tenant mismatch still fails closed.
- OpenAPI permissions metadata marks the new operations `knowledge.spaces.read`;
  `apis/**` authority mirrors, route manifests, and generated TypeScript/Rust
  backend SDKs are regenerated through the canonical scripts.

## Verification

- `cargo check -p sdkwork-routes-knowledgebase-backend-api -p sdkwork-routes-knowledgebase-app-api --tests`
- `cargo test -p sdkwork-routes-knowledgebase-backend-api --test backend_openapi_routes` — 7 passed
- `node tools/align-knowledgebase-openapi-standard.mjs --check`
- `node tools/apply-knowledgebase-openapi-permissions.mjs --check`
- `node tools/sync-route-manifest-json.mjs --check`
- `node tools/materialize-apis-authority.mjs --check`
- `node sdks/standardize-knowledgebase-sdk-family.mjs --check`
