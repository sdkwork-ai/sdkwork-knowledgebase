# Knowledgebase Writing Agent Integration

- Status: active
- Owner: `knowledgebase-platform`
- Consumers: Knowledgebase PC notes editor, the notes right panel, and the WeChat writing editor panel
- Producer: `sdkwork-agents` official writing agent catalog

## 1. Scope

Every AI writing capability in the notes surface is executed by an official
`sdkwork-agents` writing agent:

- **Inline editor actions** — the selection bubble menu (`EditorBubbleMenu`)
  runs polish, continue, summarize, translate, explain, fix grammar, shorten,
  expand, brainstorm, and custom instructions.
- **Right-side conversation panel** (`AiAssistantPanel`, mounted by
  `EditorPanel`, `NotesWorkspace`, and `WechatPublishPage`) — the mounted Core
  Skills and the conversation itself. The new-note workspace mounts its own
  open-by-default panel with the same runtime and apply actions.
- **Document application** — an assistant reply can be inserted at the cursor
  or replace the current selection, the same contract Notion-style editors
  expose for generated text.
- **WeChat article rewrite** — the publish page's full-rewrite action runs the
  editor writing agent against the article body and replaces the content,
  instead of the former Knowledgebase RAG rewrite call.

The Knowledgebase product owns no agent orchestration and adds no frontend
proxy route. It resolves which catalog agent runs, keeps one durable session
per document, and applies the returned text to the open document.

## 2. System Runtime

`apps/sdkwork-knowledgebase-pc/packages/sdkwork-knowledgebase-pc-knowledgebase/src/services/knowledgebaseAgentRuntime.ts`
is the single system-level entrypoint for both surfaces:

| Concern | Contract |
| --- | --- |
| Catalog | `loadWritingAgentCatalog` lists `scope=market` pages and keeps `managementProfile.categoryId === "writing"`, cached for five minutes |
| Default agent | the panel uses the article writer (`writing-article-writer`); inline transforms use the editor (`writing-editor`); an unknown catalog falls back to the first entry |
| Session | one server-generated session per surface + agent + document; explicit panel session ids win, and a document-less turn never shares an implicit lease |
| Definition | `resolveAgentDefinition` composes the agent's `managementProfile.systemPrompt`, its skill-slot pre-delivery check (from `toolkit.retrieve().assembledSystemPrompt`), and its `model`; a missing profile is filled by one cached agent read |
| Turn | `runKnowledgebaseAgentTurn` sends the composed system prompt plus `requestedModelId` and streams the kernel-v1 event protocol |
| Instruction | `buildEditorAgentMessage` localizes the action, quotes the exact selection, and constrains the reply to insertable text |
| Output | `extractEditableAgentText` removes a single code fence and a leading preamble before the editor converts Markdown to sanitized HTML |
| Account change | `resetKnowledgebaseAgentRuntimeState` clears catalog pages and session leases through `knowledgebaseIdentityCleanup` |

Two surfaces never share a transcript: the panel owns its message list and
passes its session id explicitly, while the editor reuses the document lease so
successive inline edits stay in one thread. Switching the agent or the open
document resets the panel thread so note A never leaks into note B.

The Agents app API treats the request-level `systemPrompt` as the agent
definition, and the official Agents PC client sends the management-profile
prompt on every turn. The Knowledgebase runtime does the same and additionally
merges the skill-slot instructions, so the agent keeps its persona, standards,
workflow, and pre-delivery quality gate while answering against the note. The
open note and any attached reference titles are a bounded (6000-character)
reference block inside that prompt, never a replacement for the definition.

## 3. Backend Contract

The integration consumes the generated Agents app SDK
(`@sdkwork/agents-app-sdk`) and calls only the Agents app API.

| Step | App API operation | Purpose |
| --- | --- | --- |
| List | `GET /app/v3/api/ai/agents?scope=market` | Read public agents and keep `managementProfile.categoryId === "writing"` |
| Reuse | `GET /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}` | Continue the document's live session |
| Create | `POST /app/v3/api/ai/agents/{agentId}/sessions` | Start a server-generated session with Knowledgebase source context |
| Turn | `POST /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/turns?stream=true&event_protocol=kernel-v1` | Stream the answer, reasoning, and MCP tool events |
| Toolkit | `GET /app/v3/api/ai/agents/{agentId}/toolkit` | Read the assembled skill-slot prompt that gates the deliverable |

Session and turn requests carry the idempotency key and payload hash the app
API requires. Turn `systemPrompt` carries the complete agent definition plus
the note title/body/selection context (the body is bounded to 6000 characters
by `buildWritingAgentTurnBody`), and `requestedModelId` carries the agent's
configured model, so the managed definition is the one that runs.

## 4. Catalog And Database Initialization

The six writing agents are seeded from
[`sdkwork-agents/scripts/agent-catalog/catalog.mjs`](../../../../sdkwork-agents/scripts/agent-catalog/catalog.mjs)
through the standard database lifecycle; no application code creates them.
Every agent carries one knowledge binding, one memory binding, one or more MCP
bindings, and one skill binding. The Knowledgebase module owns only the
`kb_space` rows the agents reference.

Expected live gate (`database/verification/agent_catalog_checks.sql`):
71 catalog agents (64 conversation + 7 local-execution), 71 versions, 364
composition slots, 64 knowledge spaces, 64 memory spaces, 18 MCP servers, 16
MCP categories, and 18 draft MCP connectors.

| Agent | Knowledge space | `policy_json.spaceId` | Space category |
| --- | --- | --- | --- |
| `agent.writing.novelist` | `knowledge.base.writing-novelist` | `533000000000000059` | `novel` |
| `agent.writing.book.author` | `knowledge.base.writing-book-author` | `533000000000000060` | `book` |
| `agent.writing.news.reporter` | `knowledge.base.writing-news-reporter` | `533000000000000061` | `news` |
| `agent.writing.article.writer` | `knowledge.base.writing-article-writer` | `533000000000000062` | `article` |
| `agent.writing.copywriter` | `knowledge.base.writing-copywriter` | `533000000000000063` | `copywriting` |
| `agent.writing.editor` | `knowledge.base.writing-editor` | `533000000000000064` | `general` |

The seed (`database/seeds/common/003_writing_space_categories.sql`) assigns those categories.
Automation, Skills, and MCP resolve the matching category knowledge base instead of hard-coding
a space id; see
[REQ-2026-1227-knowledge-space-categories.md](../../product/requirements/REQ-2026-1227-knowledge-space-categories.md).

The Knowledgebase seed, the memory seed (`534000000000000059..064`), and the MCP
seed (`mcp.sdkwork.writing-sources`, `mcp.sdkwork.knowledgebase-notes`) carry the
same `1.5.0` catalog revision, so a deployment that ran `pnpm db:seed` in all
four owning repositories has the agents, spaces, and connectors.

The agents' management profiles are localized through the `zh-CN` / `en-US`
locale seeds; a deployment that only migrated its schema (without `db:seed`)
serves an empty agent list, and this integration then fails closed with
`KnowledgebaseErrorCodes.API_UNAVAILABLE_AGENTS`.

## 5. Writing Capability And MCP

| MCP server | Declared tools | Tool policy |
| --- | --- | --- |
| `mcp.sdkwork.writing-sources` | `lookup_style_guide`, `verify_fact`, `check_citation` | `read-only` |
| `mcp.sdkwork.knowledgebase-notes` | `search_notes`, `read_note`, `create_note`, `update_note`, `append_note` | `read-write` |

Agent streams emit kernel-v1 tool events
(`agent.stream.tool.call.start`, `agent.stream.tool.result`). The panel folds
them into per-call cards that show a running spinner, then success or failure
with the tool result. Connectors stay in catalog draft until an operator
publishes an endpoint and credentials; until then the declared tool names
describe intent and the runtime exposes no unchecked tool. Document writes that
do not depend on MCP therefore travel as assistant text and apply through the
panel's insert/replace actions or the editor's inline transform.

## 6. Core Skills

The panel mounts five browser-side skills from
`KNOWLEDGEBASE_AGENT_CORE_SKILLS`: standard layout, headline optimization,
quote insertion, publish diagnostics, and deep rewrite. Each chip sends its
localized command as a real agent turn against the open document — the panel
never runs a local rule engine, never fabricates a success, and disables the
chips only while a turn is already streaming.

## 6.1 No Non-Agent AI Path

The notes surface has exactly one AI execution path. The right panel runs
`runKnowledgebaseAgentTurn` for chat, suggestions, and Core Skills; the inline
bubble menu runs `runKnowledgebaseAgentTurn` for selection transforms; and both
apply replies through `applyAssistantTextToEditor`. When no writing agent can be
resolved, the panel fails closed with the typed
`KnowledgebaseErrorCodes.API_UNAVAILABLE_AGENTS` error instead of falling back
to the Knowledgebase RAG chat. The former model selector and `onSendMessage`
RAG hook were removed with that fallback so a second AI path cannot reappear.

## 7. Failure Behavior

- Missing or unconfigured Agents SDK: the picker shows the typed
  `api.unavailable.agents` message with a retry action; a panel send fails
  closed with the same typed error (there is no non-agent fallback).
- Unparseable or server-rejected sessions: a fresh server-generated session is
  created on the next send.
- A stored agent that is no longer in the tenant catalog is replaced by the
  system default on panel mount.
- Terminal stream errors: the SDK problem is rendered through
  `resolveUserFacingErrorMessage`; partial streamed text is kept.
- Stop: the panel invalidates the generation token so late deltas cannot append
  to the transcript.
- Editor transforms: a reply with no insertable text leaves the document
  untouched; a selection that shifted while the turn ran falls back to the live
  cursor instead of overwriting a stale range.

## 8. Verification

```powershell
cd sdkwork-knowledgebase/apps/sdkwork-knowledgebase-pc
pnpm lint
pnpm test:e2e:install   # once per machine
pnpm test:e2e           # browser flow against the mocked Agents app API
cd packages/sdkwork-knowledgebase-pc-core && pnpm test
cd ../sdkwork-knowledgebase-pc-knowledgebase && pnpm test
```

The feature suite covers catalog filtering and caching, system-default
resolution, complete agent-definition composition (prompt, skill gate, model,
and cache), session continuity and reset, turn payload construction, editor
instruction localization, editable-output extraction, MCP tool-event reduction,
streamed completion, and source-level wiring guarantees for the new-note
workspace. The browser suite
([`agentWriting.flow.spec.ts`](../../../apps/sdkwork-knowledgebase-pc/e2e/agentWriting.flow.spec.ts))
loads the notes workspace, streams a real agent turn through the mocked Agents
app API, and asserts the reply is inserted into the note. From the repository
root, `pnpm check:app-composition`,
`pnpm check:client-env`, and `pnpm check:pc-app-hygiene` cover workspace
registration, runtime env materialization, and PC package hygiene.

Catalog evidence:

```powershell
cd sdkwork-agents
pnpm check:agent-catalog
node scripts/verify-agent-catalog.mjs
node --test tests/contract/agent-catalog.contract.test.mjs
pnpm db:validate
```
