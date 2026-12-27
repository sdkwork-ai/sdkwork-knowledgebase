# Request Contract

Owner: `sdkwork-knowledgebase`

Authority: the repository's application API and generated `@sdkwork/knowledgebase-app-sdk`
operations. This reference records only this skill's binding.

## Operations

| Operation | Use | Side effect |
|---|---|---|
| `spaces.list` | List accessible spaces for choosing a target or resolving a category | None |
| `ingests.create` | Create a new Markdown document by ingestion | Creates a document; requires body `idempotencyKey` |
| `ingests.retrieve` | Read and refresh one ingestion job | None |
| `documents.list` | Find the document produced by a successful ingestion | None |
| `documents.update` | Apply the requested visibility after successful ingestion | Updates document metadata |
| `okf.concepts.update` | Create or update one wiki concept page | Upserts content; `publish: true` makes it visible |

The ingestion write key is a body field of `knowledge.ingests.create`. It is not the protocol's
top-level `idempotencyKey`, because the owning generated operation declares it in its request body.
The other operations do not accept an idempotency key here.

## Space Selection

`node scripts/spaces.mjs` accepts only optional `scope` (`personal`, `team`, `public`,
`enterprise`), optional `category` (`general`, `news`, `article`, `blog`, `report`, `academic`,
`copywriting`, `documentation`, `guide`, `faq`, `policy`, `note`, `novel`, `book`, `script`,
`poetry`), and optional `pageSize` (1-200). It calls `spaces.list` with generated query fields
`scope`, `category`, `pageSize`, and `cursor`, follows every page, and returns normalized spaces
including `category`. Use only a returned `id` as a space id.

When `scripts/run.mjs` or `scripts/concept.mjs` receives no `spaceId`, it calls `spaces.list`
with the requested `category` (default `article` for this skill) and selects the newest returned
space. When no space matches the category it returns `not-found` /
`knowledge.space_not_found` with `details.category` and does not write.

## Article Creation

`node scripts/run.mjs` reads one JSON object on standard input. Unknown fields are rejected.

| Field | Required | Mapping |
|---|---|---|
| `spaceId` | no | Non-empty string -> `body.spaceId`. Use a returned id. When omitted, `category` selects the target space. |
| `category` | no | Supported knowledge-space category -> `spaces.list` query `category`. Defaults to `article` when `spaceId` is omitted. |
| `title` | yes | Non-empty string -> `body.title`. |
| `markdown` | yes | Non-empty string -> `body.payloadMarkdown`. |
| `idempotencyKey` | no | Non-empty string up to 256 characters -> `body.idempotencyKey`; generated when absent. Reuse it only for retries of the same article. |
| `visibility` | no | `private`, `space`, `organization`, or `public`. Applied by `documents.update` only after ingestion succeeds; not accepted by `ingests.create`. |
| `poll` | no | Local only: `timeoutSeconds` 1-600, default 120; `intervalSeconds` 0.5-15, default 2. |

The script calls `ingests.create` once with exactly the mapped body. On success it polls
`ingests.retrieve` with `input.path.ingestId` until the job is `succeeded`, `failed`, or
`cancelled`, or the wait budget expires. On `succeeded` it calls `documents.list` with
`input.query {spaceId, pageSize: 200, cursor}`, follows every page, matches the returned title
exactly, and chooses the highest numeric document id. This recovers the new document because the
ingestion record itself does not carry a document id. If `visibility` was supplied, it calls
`documents.update` with `input.path.documentId` and body `{spaceId, title, visibility}`.

Success result:

```json
{
  "ingestId": "<id>",
  "spaceId": "<space id>",
  "title": "<title>",
  "state": "succeeded",
  "idempotencyKey": "<body idempotency key>",
  "document": {
    "id": "<document id>",
    "spaceId": "<space id>",
    "title": "<title>",
    "visibility": "space",
    "contentState": "<service value>",
    "indexState": "<service value>"
  }
}
```

A still-running job returns `unavailable` / `knowledge.ingest_still_running`, `retryable: true`,
with `details.ingestId`, `details.spaceId`, `details.title`, and `details.idempotencyKey`. Resume
with the id; do not create a second article. A `failed` or `cancelled` job returns protocol `failed`
with `knowledge.ingest_failed` or `knowledge.ingest_cancelled`.

### Resume

`node scripts/retrieve.mjs` accepts `ingestId`, `spaceId`, and `title` (all required), plus optional
`visibility` and `poll`. It calls only `ingests.retrieve`, then the same document lookup and
optional visibility update. It never calls `ingests.create`.

## Wiki Concept Upsert

`node scripts/concept.mjs` accepts:

| Field | Required | Mapping |
|---|---|---|
| `spaceId` | no | Non-empty string -> `body.spaceId`. When omitted, `category` selects the target space. |
| `category` | no | Supported knowledge-space category -> `spaces.list` query `category`. Defaults to `article` when `spaceId` is omitted. |
| `title` | yes | Non-empty string; used to derive a concept id when absent. |
| `markdown` | yes | Non-empty string -> `body.markdown`. |
| `conceptId` | no | Non-empty string -> `body.conceptId`; when omitted the script uses the lowercase slug of the title (non-alphanumeric runs become `-`, 64-character cap), or `article-<8-hex FNV-1a>` for an empty slug. |
| `publish` | no | Boolean, default false -> `body.publish`. Set true only when the user requested publication or accepted it. |

The script calls `okf.concepts.update` once with `input.body {spaceId, conceptId, markdown,
publish}`. Its result contains `conceptId`, `title`, `spaceId`, `state` (`published` or `draft`),
and `updatedAt` when the service returns it. Omitting `conceptId` for an existing title can target
the derived concept; pass an existing id explicitly when the user means that page.

## Outcomes

Non-`ok` statuses are passed through. `auth-required`, `consent-required`, `context-required`,
`grant-invalid`, `permission-denied`, `insufficient-balance`, and `quota-exceeded` stop the write
and belong to the runtime's existing flow. `invalid-input` must be corrected, not retried
unchanged. `unavailable` preserves `retryable`; only a retryable failure with the original
idempotency identity may repeat a create, and resuming an ingestion uses `retrieve.mjs`.
