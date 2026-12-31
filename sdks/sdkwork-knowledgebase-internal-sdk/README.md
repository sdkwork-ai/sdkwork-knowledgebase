# SDKWork Knowledgebase Internal SDK

Generated clients for the ingress-token-protected Knowledgebase Internal API.

- Authority: `openapi/sdkwork-knowledgebase-internal-api.openapi.yaml`
- Derived generator input: `openapi/sdkwork-knowledgebase-internal-api.sdkgen.yaml`
- Prefix: `/internal/v3/api`
- Surface: `internal`
- Owner: `sdkwork-knowledgebase`

## Operations

The authority and both generated transports expose exactly six owner operations:

| Operation id | Method and path | Purpose |
| --- | --- | --- |
| `driveEvents.receive` | `POST /internal/v3/api/knowledgebase/drive_events` | Receive authenticated Drive node/version lifecycle events. |
| `wikiPublications.retrieve` | `GET /internal/v3/api/knowledgebase/wiki_publications/{publicationUuid}` | Retrieve an active Wiki provider and generation metadata. |
| `wikiPublications.routes.resolve` | `POST /internal/v3/api/knowledgebase/wiki_publications/{publicationUuid}/routes/resolve` | Resolve a normalized provider route or reviewed redirect. |
| `wikiPublications.contents.retrieve` | `GET /internal/v3/api/knowledgebase/wiki_publications/{publicationUuid}/contents/{contentHandle}` | Retrieve the exact currently public pinned representation. |
| `wikiPublications.navigation.list` | `GET /internal/v3/api/knowledgebase/wiki_publications/{publicationUuid}/navigation` | List a keyset-paginated public navigation window. |
| `wikiPublications.pages.search` | `GET /internal/v3/api/knowledgebase/wiki_publications/{publicationUuid}/pages/search` | Search a keyset-paginated public metadata projection. |

Tenant and organization scope come from the authenticated internal principal, never URL/body
selectors. Ineligible, private, paused, wrong-scope, and missing public resources use the same
non-disclosing not-found class.

The current content operation validates the opaque handle, page public version, exact Drive version,
length, and SHA-256, then returns a buffered representation capped at 16 MiB. It does not expose a
Range or streaming contract. The current search operation covers title, canonical route, and source
path metadata; it is not rendition-backed full-text search.

## Generation

Generation is owned by `tools/knowledgebase_sdk_generate.mjs` and invokes the canonical
`../sdkwork-sdk-generator/bin/sdkgen.js`. Generated transport output is limited to
`generated/server-openapi`; it must not be hand-edited. Consumers import the private composed
facade `@sdkwork/knowledgebase-internal-sdk`, which delegates to the generated client. Raw HTTP
clients, manual ingress-token headers, and local DTO copies are forbidden.

## Verification

```text
node sdks/sdkwork-knowledgebase-internal-sdk/bin/generate-sdk.mjs --check
node --test sdks/sdkwork-knowledgebase-internal-sdk/tests/sdk-family-smoke.test.mjs
pnpm --dir sdks/sdkwork-knowledgebase-internal-sdk/sdkwork-knowledgebase-internal-sdk-typescript typecheck
```

<!-- sdkwork:sdk-docs:start -->
<!-- sdkwork-docs:hash=b9770035dc320f759d799e0a62d9ee957a1f2753af3bf3d1a2bf6b682246c782 template=1 -->
## SDK Capability Reference (Generated)

> Generated from `sdk-manifest.json`, `specs/component.spec.json`, and the family OpenAPI contract by `sdkwork-specs/tools/sync-sdk-docs.mjs`. Do not edit this block by hand; run the sync command after regenerating the SDK.

### Contract

| Fact | Value |
| --- | --- |
| Title | SDKWork Knowledgebase Internal API SDK |
| SDK family | `sdkwork-knowledgebase-internal-sdk` |
| SDK owner | `sdkwork-knowledgebase` |
| API authority | `sdkwork-knowledgebase-internal-api` |
| Surface | `internal-api` |
| API prefix | `/internal/v3/api` |
| Protocol | `http-openapi` |
| Auth | ingress-token |
| Primary client | `SdkworkKnowledgebaseInternalClient` |
| License | `AGPL-3.0-or-later` |

### Resource Operations

| Resource | Action | HTTP | Auth | Call path | Summary |
| --- | --- | --- | --- | --- | --- |
| `knowledgebaseInternalWiki.driveEvents` | `receive` | `POST /internal/v3/api/knowledgebase/drive_events` | ingress-token | `knowledgebaseInternalWiki.driveEvents.receive` | Receive a signed Drive event for a Wiki source scope |
| `knowledgebaseInternalWiki.wikiPublications` | `retrieve` | `GET /internal/v3/api/knowledgebase/wiki_publications/{publicationUuid}` | ingress-token | `knowledgebaseInternalWiki.wikiPublications.retrieve` | Retrieve an active public Wiki publication |
| `knowledgebaseInternalWiki.wikiPublications.routes` | `resolve` | `POST /internal/v3/api/knowledgebase/wiki_publications/{publicationUuid}/routes/resolve` | ingress-token | `knowledgebaseInternalWiki.wikiPublications.routes.resolve` | Resolve one normalized public Wiki route |
| `knowledgebaseInternalWiki.wikiPublications.contents` | `retrieve` | `GET /internal/v3/api/knowledgebase/wiki_publications/{publicationUuid}/contents/{contentHandle}` | ingress-token | `knowledgebaseInternalWiki.wikiPublications.contents.retrieve` | Retrieve one bounded pinned public Wiki representation |
| `knowledgebaseInternalWiki.wikiPublications.navigation` | `list` | `GET /internal/v3/api/knowledgebase/wiki_publications/{publicationUuid}/navigation` | ingress-token | `knowledgebaseInternalWiki.wikiPublications.navigation.list` | List public Wiki navigation pages |
| `knowledgebaseInternalWiki.wikiPublications.pages` | `search` | `GET /internal/v3/api/knowledgebase/wiki_publications/{publicationUuid}/pages/search` | ingress-token | `knowledgebaseInternalWiki.wikiPublications.pages.search` | Search public Wiki page metadata |

### Language Packages

| Language | Package | Install | Workspace | Status |
| --- | --- | --- | --- | --- |
| TypeScript | `@sdkwork/knowledgebase-internal-sdk` | `npm install @sdkwork/knowledgebase-internal-sdk` | `sdkwork-knowledgebase-internal-sdk-typescript` | materialized |
| Rust | `sdkwork-knowledgebase-internal-sdk` | `cargo add sdkwork-knowledgebase-internal-sdk` | `sdkwork-knowledgebase-internal-sdk-rust` | materialized |

### Dependency SDKs

No dependency SDKs declared (`sdkDependencies: []`).

### Agent And Machine Entrypoints

- [AGENTS.md](AGENTS.md) — agent integration guide
- [sdk-capabilities.json](sdk-capabilities.json) — machine-readable capability index
- [knowledgebase-internal-sdk-integration/SKILL.md](skills/knowledgebase-internal-sdk-integration/SKILL.md) — integration skill (declared in [skills/README.md](skills/README.md))
- Generated language READMEs: `sdkwork-knowledgebase-internal-sdk-typescript/generated/server-openapi/README.md`, `sdkwork-knowledgebase-internal-sdk-rust/generated/server-openapi/README.md`

### Regenerate And Verify

Run from the repository root:

```bash
node sdks/sdkwork-knowledgebase-internal-sdk/bin/generate-sdk.mjs
node ../sdkwork-specs/tools/sync-sdk-docs.mjs --repo .
node ../sdkwork-specs/tools/check-sdk-docs-standard.mjs --repo .
```

### License

`AGPL-3.0-or-later` — see repository [LICENSE](../../LICENSE).
<!-- sdkwork:sdk-docs:end -->
