---
name: knowledge-base-search
description: "Use when the user asks to search or retrieve relevant passages from one or more knowledge bases, with citations."
owner: "sdkwork-knowledgebase"
module: "sdkwork-knowledgebase"
standards: AGENT_SKILLS_SPEC.md, SKILL_CAPABILITY_PROTOCOL_SPEC.md, PRIVACY_SPEC.md
---

# Knowledge Base Search

Retrieve relevant, attributable passages from knowledge spaces owned by `sdkwork-knowledgebase`.
The skill resolves the target spaces, calls the owning retrieval app-api through the runtime
capability bridge, and reports only returned passages and citations.

## When to use

Use this skill when the user asks:

- what a knowledge base says about a topic;
- to find relevant passages or documents across one or more knowledge spaces;
- for an answer grounded in a named knowledge base and accompanied by citations.

Do not use this skill for:

- general web search or content outside the accessible knowledge spaces;
- writing, ingesting, or updating an article — use `knowledge-article-writing`;
- a request with no target space and no accessible spaces to select from: report that instead of
  inventing a space.

## Inputs

- The user's query and language.
- The target knowledge space ids. If the user names them instead of ids, or gives only a
  supported content category (general, news, article, blog, report, academic, copywriting,
  documentation, guide, faq, policy, note, novel, book, script, poetry), list accessible spaces
  with `scripts/spaces.mjs` (optional `category` filter) and match names or choose the returned
  category space first.
- Optional retrieval controls the user or runtime fixed: `topK`, retrieval `methods`, metadata
  filters, and context budget.
- `references/request-contract.md` for the exact input, operation binding, and returned hit shape.
- `scripts/spaces.mjs` to list accessible spaces; `scripts/run.mjs` to retrieve passages.
- A runtime capability bridge exposed as `sdkwork-capability` or named by
  `SDKWORK_CAPABILITY_BIN`.

## Workflow

1. Resolve the target spaces. Run `node scripts/spaces.mjs` with `{}` when the user has not supplied
   ids, or with `{category}` when the user names a news/article/novel/general category. Match a
   user-named space only against returned names; ask when more than one could match. Use only ids
   returned by the service or supplied by the user.
2. Build the JSON input for `scripts/run.mjs` as described in `references/request-contract.md`.
   Do not add spaces merely because they are accessible.
3. Run `node scripts/run.mjs` with the JSON on standard input. The script performs one retrieval; it
   does not create or alter documents.
4. On `ok`, read `result.hits` and `result.citationsAvailable`. Use only returned content and
   attribution. When no usable hit exists, say that no matching passage was returned; do not fill
   the gap from memory.
5. On a non-`ok` outcome, stop dependent work and report the typed status. The runtime owns sign-in,
   consent, context, permission, and balance flows; this is a read operation with no balance prompt
   unless the service explicitly returns one.

## Rules

- Follow `SKILL_CAPABILITY_PROTOCOL_SPEC.md`: use only `spaces.list` and `retrievals.create` through
  the runtime capability bridge. Do not add login, token, raw HTTP, account, or payer handling.
- Scope every retrieval to spaces the user named or selected from the authentic list. Never infer
  access from a space name, cached result, or another user's context.
- Preserve returned citation bindings and document identity. Do not fabricate a citation, a
  document id, or a quotation. Keep direct quotes short and clearly marked as quotations.
- Query text may contain personal data. Send only what the task needs and do not echo private
  content into logs or artifacts, per `PRIVACY_SPEC.md`.
- Do not save, ingest, or update knowledge content from this skill. Use `knowledge-article-writing`
  when the user asks to write.

## Verification

Repository maintenance, from the repository root:

```bash
node ../sdkwork-specs/tools/check-agent-skills.mjs --root .
```

A completed search satisfies all of these:

- the response has a matching `protocolVersion` and `requestId`;
- `status` is `ok` and every reported passage came from `result.hits`;
- every source id and citation is present in the returned hit rather than invented;
- when there are no usable hits, the report states that instead of claiming an answer.

## Output

Answer in the user's language using the returned passages. Include the source titles and citation
metadata available on each used hit. When the result is incomplete, state what is missing. Report a
typed failure without claiming that a passage was found. Leave no repository artifacts.
