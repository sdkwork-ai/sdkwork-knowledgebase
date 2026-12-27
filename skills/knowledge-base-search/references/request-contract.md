# Request Contract

Owner: `sdkwork-knowledgebase`

Authority: the repository's application API and generated `@sdkwork/knowledgebase-app-sdk`
operations. This reference records only this skill's binding.

## Operations

| Operation | Use | Side effect |
|---|---|---|
| `spaces.list` | List accessible knowledge spaces for space selection | None |
| `retrievals.create` | Retrieve relevant passages from the selected spaces | None; it is a retrieval request |

No operation here creates, updates, ingests, or deletes a document. No idempotency key is required
by these operations, and the script sends no protocol-level idempotency key.

## `scripts/spaces.mjs`

Reads one JSON object on standard input. Unknown fields are rejected.

| Field | Required | Mapping |
|---|---|---|
| `scope` | no | One of `personal`, `team`, `public`, `enterprise` -> `input.query.scope`. |
| `category` | no | One of `general`, `news`, `article`, `blog`, `report`, `academic`, `copywriting`, `documentation`, `guide`, `faq`, `policy`, `note`, `novel`, `book`, `script`, `poetry` -> `input.query.category`. |
| `pageSize` | no | Integer from 1 to 200 -> `input.query.pageSize`; the script follows `cursor` until `hasMore` is false. |

It calls only `spaces.list`. The normalized `result.items` entries contain `id`, `name`,
`description`, `scope`, `category`, `status`, and `driveSpaceId` when returned by the service.
Use an `id` from this list as a value in `spaceIds` below.

## `scripts/run.mjs`

Reads one JSON object on standard input. Unknown fields are rejected.

| Field | Required | Mapping |
|---|---|---|
| `query` | yes | Non-empty string -> `body.query`. |
| `spaceIds` | yes | Non-empty ordered string array of accessible space ids. Each becomes a `body.bindings[]` entry `{spaceId, priority: 0, topK}` with duplicate ids removed. |
| `topK` | no | Positive integer, default 5 -> `body.topK` and each binding's `topK`. |
| `methods` | no | Array drawn from `exact`, `keyword`, `full_text`, `structured`, `graph`, `vector`, `hybrid`, `llm_rerank`, `external` -> `body.methods`. |
| `metadata` | no | Array of `{key, value}` strings -> `body.metadata` filters. |
| `contextBudgetTokens` | no | Positive integer -> `body.contextBudgetTokens`. |
| `includeCitations` | no | Boolean, default true -> `body.includeCitations`. |
| `includeTrace` | no | Boolean, default false -> `body.includeTrace`. |

Example:

```json
{
  "query": "How does the return policy handle opened products?",
  "spaceIds": ["15"],
  "topK": 5,
  "includeCitations": true
}
```

The script calls `retrievals.create` once. It returns `retrievalId`, the query, selected
`spaceIds`, normalized `hits`, and `citationsAvailable`. Each hit retains only the retrieval fields
useful to the answer: `chunkId`, `documentId`, `documentVersionId`, `spaceId`, `title`, `content`,
`score`, `rank`, `tokenCount`, `retrievalMethod`, and `citation`. If `includeTrace` is true,
`trace` is returned when present. Internal user, tenant, and organization identifiers are omitted.

## Outcomes

The normal result is a protocol `ok` with `result.retrievalId` and `result.hits`. An empty `hits`
array is a successful retrieval with no matching passage, not permission to invent an answer.

Non-`ok` statuses are forwarded without reinterpretation. In particular, `auth-required`,
`context-required`, `permission-denied`, and `grant-invalid` stop this read and belong to the
runtime's existing session or delegated-grant flow. `invalid-input` means the request violates
this contract or the generated API and must be corrected rather than retried unchanged.
