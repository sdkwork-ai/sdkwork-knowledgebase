import { isBlank, sha256Hash, uuid } from '@sdkwork/utils';
import {
  KnowledgebaseErrorCodes,
  completeAgentTurnStream,
  getKnowledgebaseAgentsAppSdkClient,
  isKnowledgebaseAgentsApiAvailable,
  throwKnowledgebaseError,
  type AgentRecord,
  type AgentSessionRecord,
  type CreateAgentSessionRequest,
  type CreateAgentTurnRequest,
  type SdkworkAgentsAppClient,
  type TurnRichToolEvent,
} from 'sdkwork-knowledgebase-pc-core';

import type { McpToolCall } from './mcpAgent';

/**
 * Catalog category owned by `sdkwork-agents` for the writing agents
 * (`agent.writing.*`). The Agents app-api list operation has no category
 * filter, so the market page is bounded and filtered client-side by this
 * stable catalog value.
 */
export const WRITING_AGENT_CATEGORY_ID = 'writing';

/** `API_SPEC.md` §14 page-size ceiling for the Agents app-api list. */
const WRITING_AGENT_PAGE_SIZE = 200;
/** Defensive bound so a misbehaving pageInfo cannot loop forever. */
const WRITING_AGENT_MAX_PAGES = 4;

/** Catalog order keeps the picker stable across tenants and locales. */
const WRITING_AGENT_CODE_ORDER = [
  'writing-novelist',
  'writing-book-author',
  'writing-news-reporter',
  'writing-article-writer',
  'writing-copywriter',
  'writing-editor',
];

export interface WritingAgent {
  agentId: string;
  code: string;
  name: string;
  description: string;
  /**
   * The agent's own management-profile system prompt. It is the agent
   * definition the turn must carry, exactly as the official Agents clients do.
   */
  systemPrompt?: string;
  /** Agent-level model id from the management profile. */
  model?: string;
  iconName?: string;
  color?: string;
  suggestedPrompts: string[];
  welcomeMessage?: string;
  tags: string[];
}

export interface WritingAgentDocumentContext {
  title?: string;
  content?: string;
  selectedText?: string;
  /** Titles of other documents the user attached to this turn. */
  references?: string[];
}

export interface WritingAgentTurnResult {
  content: string;
  toolCalls: McpToolCall[];
  citations: Array<{
    documentId?: string | null;
    conceptId?: string | null;
    title: string;
    snippet?: string | null;
  }>;
}

export interface WritingAgentTurnHandlers {
  onDelta?: (delta: string) => void;
  onReasoning?: (reasoning: string) => void;
  onToolEvent?: (event: TurnRichToolEvent) => void;
}

export interface WritingAgentSessionInput {
  agentId: string;
  sessionId?: string;
  title?: string;
  sourceContextKind?: string;
  sourceContextId?: string;
}

function agentsClient(): SdkworkAgentsAppClient {
  if (!isKnowledgebaseAgentsApiAvailable()) {
    throwKnowledgebaseError(KnowledgebaseErrorCodes.API_UNAVAILABLE_AGENTS);
  }
  return getKnowledgebaseAgentsAppSdkClient().client;
}

function categoryOf(record: AgentRecord): string | undefined {
  const profileCategory = record.managementProfile?.categoryId;
  if (typeof profileCategory === 'string' && !isBlank(profileCategory)) {
    return profileCategory.trim();
  }
  const manifestDomain = record.manifest?.['domain'];
  return typeof manifestDomain === 'string' ? manifestDomain.trim() : undefined;
}

function toWritingAgent(record: AgentRecord): WritingAgent {
  const profile = record.managementProfile;
  return {
    agentId: record.agentId,
    code: record.code,
    name: record.displayName,
    description: record.description ?? '',
    ...(profile?.systemPrompt ? { systemPrompt: profile.systemPrompt } : {}),
    ...(profile?.model ? { model: profile.model } : {}),
    ...(profile?.iconName ? { iconName: profile.iconName } : {}),
    ...(profile?.color ? { color: profile.color } : {}),
    suggestedPrompts: profile?.suggestedPrompts ?? [],
    ...(profile?.welcomeMessage ? { welcomeMessage: profile.welcomeMessage } : {}),
    tags: record.tags ?? [],
  };
}

function compareWritingAgents(left: WritingAgent, right: WritingAgent): number {
  const leftIndex = WRITING_AGENT_CODE_ORDER.indexOf(left.code);
  const rightIndex = WRITING_AGENT_CODE_ORDER.indexOf(right.code);
  if (leftIndex !== -1 || rightIndex !== -1) {
    if (leftIndex === -1) return 1;
    if (rightIndex === -1) return -1;
    return leftIndex - rightIndex;
  }
  return left.name.localeCompare(right.name);
}

/**
 * Lists the public writing agents from `sdkwork-agents` through the generated
 * app SDK. No mock catalog: the picker only ever renders agents the backend
 * actually exposes.
 */
export async function listWritingAgents(
  client: SdkworkAgentsAppClient = agentsClient(),
): Promise<WritingAgent[]> {
  const records: AgentRecord[] = [];
  for (let page = 1; page <= WRITING_AGENT_MAX_PAGES; page += 1) {
    const response = await client.ai.agents.list({
      scope: 'market',
      page,
      pageSize: WRITING_AGENT_PAGE_SIZE,
    });
    records.push(...response.items);
    if (!response.pageInfo?.hasMore) {
      break;
    }
  }

  const seen = new Set<string>();
  return records
    .filter((record) => categoryOf(record) === WRITING_AGENT_CATEGORY_ID)
    .filter((record) => {
      if (seen.has(record.agentId)) {
        return false;
      }
      seen.add(record.agentId);
      return true;
    })
    .map(toWritingAgent)
    .sort(compareWritingAgents);
}

function isReusableSession(record: AgentSessionRecord): boolean {
  return record.status !== 'closed' && record.status !== 'archived' && !record.archivedAt;
}

function buildSessionCreateRequest(input: WritingAgentSessionInput): CreateAgentSessionRequest {
  const title = typeof input.title === 'string' && !isBlank(input.title)
    ? input.title.trim()
    : 'Writing session';
  const canonical = {
    agentId: input.agentId,
    sessionKind: 'assistant',
    entrySurface: 'pc',
    sourceModule: 'knowledgebase',
    sourceContextKind: input.sourceContextKind ?? 'note',
    sourceContextId: input.sourceContextId ?? '',
    title,
  };
  return {
    sessionKind: 'assistant',
    entrySurface: 'pc',
    sourceModule: 'knowledgebase',
    ...(input.sourceContextKind ? { sourceContextKind: input.sourceContextKind } : {}),
    ...(input.sourceContextId ? { sourceContextId: input.sourceContextId } : {}),
    title,
    idempotencyKey: `kb-writing-session-${uuid()}`,
    payloadHash: `sha256:${sha256Hash(JSON.stringify(canonical))}`,
    requestedAt: new Date().toISOString(),
  };
}

/**
 * Reuses the caller's live session for this agent/document pair, otherwise
 * creates one through the Agents app SDK. The Agents app-api rejects
 * client-chosen session ids, so the returned id is always server-generated.
 */
export async function ensureWritingAgentSession(
  input: WritingAgentSessionInput,
  client: SdkworkAgentsAppClient = agentsClient(),
): Promise<string> {
  if (input.sessionId) {
    try {
      const existing = await client.ai.agents.sessions.retrieve(input.agentId, input.sessionId);
      if (isReusableSession(existing)) {
        return existing.sessionId;
      }
    } catch {
      // A missing or foreign session falls through to a fresh session.
    }
  }
  const created = await client.ai.agents.sessions.create(
    input.agentId,
    buildSessionCreateRequest(input),
  );
  const sessionId = created.sessionId;
  if (isBlank(sessionId)) {
    throw new Error('Agent session create did not return a sessionId.');
  }
  return sessionId;
}

const MAX_CONTEXT_CHARS = 6_000;

export interface WritingAgentTurnContext {
  /**
   * The agent's own management-profile system prompt. The Agents app API uses
   * the request-level system prompt as the agent definition, exactly as the
   * official Agents PC client does, so it must travel on every turn.
   */
  systemPrompt?: string;
  /** Skill-slot instructions that gate the deliverable before it is returned. */
  skillPrompt?: string;
  /** The open document the turn is about. */
  document?: WritingAgentDocumentContext;
  /** Agent-level model id from the management profile. */
  model?: string;
}

/**
 * Compose the complete turn system prompt: agent definition, its skill gate,
 * then the bounded open-document context.
 *
 * The document block is reference data. It never replaces the agent
 * definition; both travel together so the model keeps its persona, standards,
 * and pre-delivery checks while answering against the user's note.
 */
export function buildWritingAgentSystemPrompt(
  context: WritingAgentTurnContext = {},
): string | undefined {
  const sections: string[] = [];
  const agentPrompt = context.systemPrompt?.trim();
  if (agentPrompt) {
    sections.push(agentPrompt);
  }
  const skillPrompt = context.skillPrompt?.trim();
  if (skillPrompt) {
    sections.push(`## 交付前质量检查\n${skillPrompt}`);
  }

  const document = context.document;
  if (document) {
    const documentSections: string[] = [
      '## 当前知识库文档上下文',
      '以下内容来自用户当前打开的笔记，仅作为参考，不要全文复述。',
    ];
    if (typeof document.title === 'string' && !isBlank(document.title)) {
      documentSections.push(`当前文档标题：${document.title.trim()}`);
    }
    if (typeof document.selectedText === 'string' && !isBlank(document.selectedText)) {
      documentSections.push(
        `用户选中的文本（优先处理这段内容）：\n${document.selectedText.trim().slice(0, MAX_CONTEXT_CHARS)}`,
      );
    }
    if (typeof document.content === 'string' && !isBlank(document.content)) {
      documentSections.push(
        `当前文档正文（节选）：\n${document.content.trim().slice(0, MAX_CONTEXT_CHARS)}`,
      );
    }
    const references = (document.references ?? [])
      .map((title) => title.trim())
      .filter((title) => title.length > 0)
      .slice(0, 20);
    if (references.length > 0) {
      documentSections.push(`用户引入的参考文档：${references.join('、')}`);
    }
    if (documentSections.length > 2) {
      sections.push(documentSections.join('\n'));
    }
  }

  sections.push('需要写入或修改知识库笔记时，调用已授权的 MCP 工具，并在回答中说明改动位置。');
  return sections.length > 0 ? sections.join('\n\n') : undefined;
}

export function buildWritingAgentTurnBody(
  message: string,
  context: WritingAgentTurnContext = {},
): CreateAgentTurnRequest {
  const content = message.trim();
  const systemPrompt = buildWritingAgentSystemPrompt(context);
  const model = context.model?.trim();
  const requestId = `kb-writing-turn-${uuid()}`;
  const payloadHash = `sha256:${sha256Hash(JSON.stringify({
    content,
    contentType: 'text/markdown',
    systemPrompt: systemPrompt ?? '',
    requestedModelId: model ?? '',
  }))}`;
  return {
    content,
    contentType: 'text/markdown',
    turnMode: 'interactive',
    ...(systemPrompt ? { systemPrompt } : {}),
    ...(model ? { requestedModelId: model } : {}),
    idempotencyKey: requestId,
    payloadHash,
    clientRequestId: requestId,
    requestedAt: new Date().toISOString(),
  };
}

/**
 * Folds one kernel-v1 tool event into the chat transcript's tool cards. The
 * reducer is pure so the panel can update tool state while text is still
 * streaming.
 */
export function reduceWritingAgentToolEvent(
  toolCalls: McpToolCall[],
  event: TurnRichToolEvent,
): McpToolCall[] {
  const name = event.toolName ?? 'mcp_tool';
  const key = event.toolCallId ?? name;
  const index = toolCalls.findIndex((call, position) => {
    const callKey = (call as McpToolCall & { toolCallId?: string }).toolCallId ?? call.name;
    return callKey === key || (event.toolName !== undefined && call.name === event.toolName && position === toolCalls.length - 1);
  });
  const current = index >= 0
    ? toolCalls[index]
    : { name, arguments: {}, status: 'running' as const };
  const next: McpToolCall & { toolCallId?: string } = { ...current, toolCallId: key, name };
  if (event.phase === 'start') {
    next.status = 'running';
  } else if (event.phase === 'delta') {
    next.status = 'running';
  } else {
    next.status = event.isError ? 'failed' : 'success';
    if (event.result) {
      next.result = event.result;
    }
  }
  if (index < 0) {
    return [...toolCalls, next];
  }
  return toolCalls.map((call, position) => (position === index ? next : call));
}

function findAssistantOutput(
  items: Array<{ kind?: string; content?: string | null }>,
): { content: string } | undefined {
  for (let index = items.length - 1; index >= 0; index -= 1) {
    const item = items[index];
    if (item.kind === 'assistant_output') {
      return { content: item.content ?? '' };
    }
  }
  return undefined;
}

/**
 * Streams one writing-agent turn and returns the final assistant text plus the
 * MCP tool cards collected from the kernel-v1 stream. Streaming is fail-closed:
 * a terminal `error` frame throws the SDK problem, which the panel renders
 * through `resolveUserFacingErrorMessage`.
 */
export async function streamWritingAgentTurn(
  input: {
    agentId: string;
    sessionId: string;
    message: string;
    context?: WritingAgentDocumentContext;
    /** Agent definition (management-profile system prompt). */
    systemPrompt?: string;
    /** Skill-slot pre-delivery check instructions. */
    skillPrompt?: string;
    /** Agent-level model id. */
    model?: string;
  },
  handlers: WritingAgentTurnHandlers = {},
  client: SdkworkAgentsAppClient = agentsClient(),
): Promise<WritingAgentTurnResult> {
  if (isBlank(input.message)) {
    throwKnowledgebaseError(KnowledgebaseErrorCodes.MESSAGE_REQUIRED);
  }
  const toolCalls: McpToolCall[] = [];
  const completion = await completeAgentTurnStream(
    client,
    input.agentId,
    input.sessionId,
    buildWritingAgentTurnBody(input.message, {
      systemPrompt: input.systemPrompt,
      skillPrompt: input.skillPrompt,
      document: input.context,
      model: input.model,
    }),
    {
      onDelta: handlers.onDelta,
      onReasoning: handlers.onReasoning,
      onToolEvent: (event) => {
        const next = reduceWritingAgentToolEvent(toolCalls, event);
        toolCalls.length = 0;
        toolCalls.push(...next);
        handlers.onToolEvent?.(event);
      },
    },
  );
  const assistant = findAssistantOutput(completion.items);
  if (!assistant) {
    throw new Error('Writing agent turn did not return an assistant_output item.');
  }
  return {
    content: assistant.content.trim(),
    toolCalls: [...toolCalls],
    citations: completion.citations ?? [],
  };
}
