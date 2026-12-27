---
name: knowledge-article-writing
description: "Use when the user asks to write or save content such as news, an article, documentation, a report, a book, a script, a novel, or poetry, or create or update a wiki concept page, in a knowledge base; resolves a category knowledge base automatically when no space id is given."
owner: "sdkwork-knowledgebase"
module: "sdkwork-knowledgebase"
standards: AGENT_SKILLS_SPEC.md, SKILL_CAPABILITY_PROTOCOL_SPEC.md, PRIVACY_SPEC.md
---

# Knowledge Article Writing

Write a Markdown article into a knowledge space or upsert one wiki concept through the
`sdkwork-knowledgebase` application API. The skill resolves the target space, uses the owning
ingestion and concept operations through the runtime capability bridge, and reports the returned
document or concept identity.

## When to use

Use this skill when the user asks to:

- write or save a new Markdown news item, article, documentation page, report, or novel chapter
  into a named knowledge base;
- write into the matching category knowledge base when the user does not name a specific
  knowledge base (`category`: `general`, `news`, `article`, `blog`, `report`, `academic`,
  `copywriting`, `documentation`, `guide`, `faq`, `policy`, `note`, `novel`, `book`, `script`,
  or `poetry`; defaults to `article`);
- create or update a wiki concept page with Markdown content;
- finish an article ingestion that already returned an ingest id.

Do not use this skill for:

- searching or answering from existing knowledge — use `knowledge-base-search`;
- writing a local repository file or a media post;
- inventing a space, document, or concept id that was not returned by the service.

## Inputs

- The target space name or id, or a supported content `category` when the user does not
  specify a concrete space; the skill selects the newest accessible space in that category and
  fails with `knowledge.space_not_found` when none exists.
- The article title.
- The Markdown body, preserved as supplied unless the user asks for an editorial rewrite.
- For an in-place wiki update, an existing `conceptId`; otherwise the skill derives one from the
  title as defined in `references/request-contract.md`.
- Optional `visibility` for the created document and a deliberate `publish` choice for a concept.
- `references/request-contract.md` for exact JSON inputs, operation bindings, polling, and outputs.
- `scripts/spaces.mjs` to list spaces, `scripts/run.mjs` to create an article,
  `scripts/retrieve.mjs` to resume an ingestion, and `scripts/concept.mjs` to upsert a concept.
- A runtime capability bridge exposed as `sdkwork-capability` or named by
  `SDKWORK_CAPABILITY_BIN`.

## Workflow

1. Resolve the target space. When the user supplied an id, use it. Otherwise pass the requested
   `category` (or let the skill default to `article`) and let the script select the newest
   accessible space in that category. Run `node scripts/spaces.mjs` with `{category}` to inspect
   matching spaces or match a user-named space against returned names; ask when the target is
   ambiguous. Never invent a numeric space id.
2. For an article, confirm the category or space, title, and content, then run
   `node scripts/run.mjs` with `{title, markdown}` plus either `spaceId` or `category` and
   optional `visibility`, `idempotencyKey`, or `poll`.
3. Read the response. A still-running ingestion returns `unavailable` with
   `knowledge.ingest_still_running` and `details.ingestId`; call `node scripts/retrieve.mjs` with
   that `ingestId`, the same `spaceId` and `title`, and the same optional `visibility`. Do not start
   another write for the same logical article.
4. An ingested document has immutable content. To correct its body, write a new document or move
   the work to a concept page and update it in place; do not claim an in-place article rewrite that
   this skill did not perform.
5. For a wiki concept, run `node scripts/concept.mjs` with `{spaceId, title, markdown}` and
   optional `conceptId` or `publish`. Omit `publish` unless the user asked for the page to be
   published or accepted that step. Pass an existing `conceptId` only to update that page.
6. On a non-`ok` status, report the typed outcome and stop dependent work. Sign-in, consent,
   context, permission, balance, and grant outcomes belong to the runtime.
7. Report only the returned document or concept identity and state. Verify the operation result
   names the space and title you wrote.

## Rules

- Follow `SKILL_CAPABILITY_PROTOCOL_SPEC.md`: use only the six owning app-api operations in
  `references/request-contract.md` through the runtime capability bridge.
- Never implement login, token, raw HTTP, account, or payer logic. Never ask the user for a
  password, token, or API key to write.
- Send only content the user supplied or explicitly approved. Do not add facts silently; an
  editorial rewrite may change prose but must not invent claims, sources, or links.
- The ingestion idempotency key lives in the generated `knowledge.ingests.create` request body, not
  in the protocol's top-level idempotency field. Reuse the original key for a retry; a new logical
  article needs a new key.
- Do not create a second ingestion to poll the first. Do not publish a concept silently. Do not
  update a concept id inferred from a title when the user intended a different page.
- Preserve source attribution supplied by the user. Minimize personal data and do not include
  unrelated private material in the stored article, per `PRIVACY_SPEC.md`.

## Verification

Repository maintenance, from the repository root:

```bash
node ../sdkwork-specs/tools/check-agent-skills.mjs --root .
```

A completed write satisfies all of these:

- the response has a matching `protocolVersion` and `requestId`;
- a successful article write returns the created `documentId`, `spaceId`, `title`, and
  `state: "succeeded"`; a concept write returns the exact `conceptId` and its published or draft
  state;
- a resumed ingestion uses the reported `ingestId` and does not call
  `knowledge.ingests.create` again;
- every identity reported to the user came from a returned service result.

## Output

Report the target space, title, returned document or concept id, state, and whether a concept is a
draft or published. Report a still-running ingestion with its id and the next retrieval step.
Report typed failures without claiming the write succeeded. Leave no repository artifacts.
