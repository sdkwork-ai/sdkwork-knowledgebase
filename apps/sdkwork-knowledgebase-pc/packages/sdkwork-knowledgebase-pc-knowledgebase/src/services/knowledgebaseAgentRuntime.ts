import { isBlank } from '@sdkwork/utils';
import {
  KnowledgebaseErrorCodes,
  getKnowledgebaseAgentsAppSdkClient,
  isKnowledgebaseAgentsApiAvailable,
  throwKnowledgebaseError,
  type AgentRecord,
  type SdkworkAgentsAppClient,
} from 'sdkwork-knowledgebase-pc-core';

import {
  ensureWritingAgentSession,
  listWritingAgents,
  streamWritingAgentTurn,
  type WritingAgent,
  type WritingAgentDocumentContext,
  type WritingAgentTurnHandlers,
  type WritingAgentTurnResult,
} from './writingAgentService';

/**
 * System-level agent runtime shared by the notes editor and the right-side
 * conversation panel.
 *
 * Both surfaces address the same `sdkwork-agents` writing catalog. This module
 * owns the pieces that must not diverge between them: which agent is the
 * system default, how a session is reused per document, how an editor
 * instruction is phrased, and how the agent's Markdown is reduced to text that
 * can safely land in a document.
 */
export type KnowledgebaseAgentSurface = 'panel' | 'editor' | 'wechat';

/** Default conversation agent for article and note writing. */
export const DEFAULT_PANEL_AGENT_CODE = 'writing-article-writer';

/** Default inline-editing agent for selection transforms. */
export const DEFAULT_EDITOR_AGENT_CODE = 'writing-editor';

/**
 * Catalog freshness window. The official catalog is tenant-owned server data
 * that changes on release, so a short cache is enough to keep every toolbar
 * click from re-listing the whole market.
 */
const AGENT_CATALOG_CACHE_TTL_MS = 5 * 60 * 1000;

interface AgentCatalogCache {
  agents: WritingAgent[];
  loadedAt: number;
}

let catalogCache: AgentCatalogCache | null = null;

interface AgentSessionLease {
  sessionId: string;
}

const sessionLeases = new Map<string, AgentSessionLease>();

export interface AgentDefinition {
  systemPrompt?: string;
  model?: string;
  skillPrompt?: string;
}

interface CachedAgentDefinition extends AgentDefinition {
  loadedAt: number;
}

const definitionCache = new Map<string, CachedAgentDefinition>();

/** Drop every cached catalog page and session lease (account change, sign-out). */
export function resetKnowledgebaseAgentRuntimeState(): void {
  catalogCache = null;
  sessionLeases.clear();
  definitionCache.clear();
}

/** Provider the writing-agent catalog, reusing the cache inside its window. */
export async function loadWritingAgentCatalog(
  options: { forceRefresh?: boolean; client?: SdkworkAgentsAppClient } = {},
): Promise<WritingAgent[]> {
  const cached = catalogCache;
  if (!options.forceRefresh && cached && Date.now() - cached.loadedAt < AGENT_CATALOG_CACHE_TTL_MS) {
    return cached.agents;
  }
  const agents = await listWritingAgents(options.client);
  catalogCache = { agents, loadedAt: Date.now() };
  return agents;
}

/**
 * Resolve the system default agent for a surface.
 *
 * The preferred code wins; otherwise the catalog-wide conversation default is
 * used; otherwise the first catalog entry keeps the surface usable when the
 * deployment publishes a different writing set.
 */
export function resolveDefaultWritingAgent(
  agents: readonly WritingAgent[],
  preferredCode: string = DEFAULT_PANEL_AGENT_CODE,
): WritingAgent | null {
  if (agents.length === 0) {
    return null;
  }
  const preferred = agents.find((agent) => agent.code === preferredCode);
  if (preferred) {
    return preferred;
  }
  const panelDefault = agents.find((agent) => agent.code === DEFAULT_PANEL_AGENT_CODE);
  return panelDefault ?? agents[0] ?? null;
}

export function resolveEditorWritingAgent(agents: readonly WritingAgent[]): WritingAgent | null {
  return resolveDefaultWritingAgent(agents, DEFAULT_EDITOR_AGENT_CODE);
}

function resolveAgentsClient(client?: SdkworkAgentsAppClient): SdkworkAgentsAppClient {
  if (client) {
    return client;
  }
  if (!isKnowledgebaseAgentsApiAvailable()) {
    throwKnowledgebaseError(KnowledgebaseErrorCodes.API_UNAVAILABLE_AGENTS);
  }
  return getKnowledgebaseAgentsAppSdkClient().client;
}

/**
 * Resolve the complete agent definition a turn must carry.
 *
 * The Agents app API treats the request-level `systemPrompt` as the agent's
 * definition, and the official Agents clients send it on every turn. The
 * market list already carries it, but a stored/stale record may not, so this
 * falls back to a single agent read. The skill-slot instructions are merged in
 * because they are the agent's pre-delivery quality gate and are not otherwise
 * applied when a request prompt is present.
 */
export async function resolveAgentDefinition(
  agent: WritingAgent,
  client?: SdkworkAgentsAppClient,
): Promise<AgentDefinition> {
  const cached = definitionCache.get(agent.agentId);
  if (cached && Date.now() - cached.loadedAt < AGENT_CATALOG_CACHE_TTL_MS) {
    return cached;
  }

  const sdk = resolveAgentsClient(client);
  let record: AgentRecord | undefined;
  const needsRecord = isBlank(agent.systemPrompt) || isBlank(agent.model);
  let recordLoaded = !needsRecord;
  if (needsRecord) {
    try {
      record = await sdk.ai.agents.retrieve(agent.agentId);
      recordLoaded = true;
    } catch {
      // The market list record may already carry the profile; a failed read
      // must not block the turn.
    }
  }
  const profile = record?.managementProfile;
  let skillPrompt: string | undefined;
  let skillsLoaded = false;
  try {
    const overview = await sdk.ai.agents.toolkit.retrieve(agent.agentId);
    const assembled = overview.assembledSystemPrompt?.trim();
    skillPrompt = assembled ? assembled : undefined;
    skillsLoaded = true;
  } catch {
    // Skills are an enhancement; the turn still runs without them.
  }

  const systemPrompt = agent.systemPrompt?.trim() || profile?.systemPrompt?.trim() || undefined;
  const model = agent.model?.trim() || profile?.model?.trim() || undefined;
  const definition: CachedAgentDefinition = {
    ...(systemPrompt ? { systemPrompt } : {}),
    ...(model ? { model } : {}),
    ...(skillPrompt ? { skillPrompt } : {}),
    loadedAt: Date.now(),
  };
  // Only cache a definition that is authoritative and complete; a transient
  // read failure must be retried on the next turn instead of pinning a
  // definition-less agent for the whole cache window.
  if ((systemPrompt !== undefined || recordLoaded) && skillsLoaded) {
    definitionCache.set(agent.agentId, definition);
  }
  return definition;
}

function leaseKey(
  surface: KnowledgebaseAgentSurface,
  agentId: string,
  documentId: string | null,
): string {
  return [surface, agentId, documentId ?? ''].join('\u0000');
}

/**
 * Forget the live session lease for one surface.
 *
 * Omit `documentId` to clear every document of that surface, and omit
 * `agentId` to clear every agent. The next turn then creates a fresh
 * server-generated session instead of continuing a stale thread.
 */
export function forgetKnowledgebaseAgentSession(
  surface: KnowledgebaseAgentSurface,
  documentId?: string | null,
  agentId?: string,
): void {
  for (const key of Array.from(sessionLeases.keys())) {
    const [storedSurface, storedAgentId, storedDocumentId] = key.split('\u0000');
    if (storedSurface !== surface) {
      continue;
    }
    if (agentId !== undefined && storedAgentId !== agentId) {
      continue;
    }
    if (documentId !== undefined && storedDocumentId !== (documentId ?? '')) {
      continue;
    }
    sessionLeases.delete(key);
  }
}

export interface KnowledgebaseAgentDocument {
  documentId?: string | null;
  title?: string;
  content?: string;
  selectedText?: string;
  references?: string[];
}

export interface KnowledgebaseAgentTurnInput {
  agent: WritingAgent;
  surface: KnowledgebaseAgentSurface;
  message: string;
  document?: KnowledgebaseAgentDocument | null;
  /**
   * Explicit session to continue. The panel owns its own transcript and always
   * passes the id it holds — or `null` for a fresh thread. Omitted lets the
   * surface/document lease manage the session (the editor path).
   */
  sessionId?: string | null;
}

export interface KnowledgebaseAgentTurnOutcome extends WritingAgentTurnResult {
  sessionId: string;
}

function buildDocumentContext(
  document: KnowledgebaseAgentDocument | null | undefined,
): WritingAgentDocumentContext | undefined {
  if (!document) {
    return undefined;
  }
  const context: WritingAgentDocumentContext = {};
  if (!isBlank(document.title)) {
    context.title = document.title;
  }
  if (!isBlank(document.content)) {
    context.content = document.content;
  }
  if (!isBlank(document.selectedText)) {
    context.selectedText = document.selectedText;
  }
  if (document.references && document.references.length > 0) {
    context.references = document.references;
  }
  return Object.keys(context).length > 0 ? context : undefined;
}

/**
 * Execute one agent turn for a Knowledgebase surface.
 *
 * The turn is streamed through the generated Agents app SDK. Session
 * resolution order is: explicit id, the surface/document lease, then a new
 * server-generated session. The resolved id is written back to the lease so
 * the next turn continues the same thread.
 */
export async function runKnowledgebaseAgentTurn(
  input: KnowledgebaseAgentTurnInput,
  handlers: WritingAgentTurnHandlers = {},
  client?: SdkworkAgentsAppClient,
): Promise<KnowledgebaseAgentTurnOutcome> {
  if (isBlank(input.message)) {
    throwKnowledgebaseError(KnowledgebaseErrorCodes.MESSAGE_REQUIRED);
  }

  // The complete agent definition travels with every turn: profile system
  // prompt, pre-delivery skill check, and the agent's model.
  const definition = await resolveAgentDefinition(input.agent, client);

  const documentId = input.document?.documentId ?? null;
  const key = leaseKey(input.surface, input.agent.agentId, documentId);
  // A document-less turn (for example the panel with no open note) must not
  // share one implicit session across unrelated content. An explicit session
  // value — including `null` — always wins, so a surface that owns its own
  // transcript (the panel) can start a fresh thread without a stale lease.
  const usesLease = documentId !== null && input.sessionId === undefined;
  const lease = usesLease ? sessionLeases.get(key) : undefined;
  const sessionId = input.sessionId
    ?? lease?.sessionId;

  const documentContext = buildDocumentContext(input.document);
  const ensureInput = {
    agentId: input.agent.agentId,
    ...(sessionId ? { sessionId } : {}),
    ...(documentContext?.title ? { title: documentContext.title } : {}),
    sourceContextKind: 'note',
    ...(documentId ? { sourceContextId: documentId } : {}),
  };
  const resolvedSessionId = client
    ? await ensureWritingAgentSession(ensureInput, client)
    : await ensureWritingAgentSession(ensureInput);
  if (usesLease) {
    sessionLeases.set(key, { sessionId: resolvedSessionId });
  }

  const turnInput = {
    agentId: input.agent.agentId,
    sessionId: resolvedSessionId,
    message: input.message,
    ...(definition.systemPrompt ? { systemPrompt: definition.systemPrompt } : {}),
    ...(definition.skillPrompt ? { skillPrompt: definition.skillPrompt } : {}),
    ...(definition.model ? { model: definition.model } : {}),
    ...(documentContext ? { context: documentContext } : {}),
  };
  const result = client
    ? await streamWritingAgentTurn(turnInput, handlers, client)
    : await streamWritingAgentTurn(turnInput, handlers);

  return { ...result, sessionId: resolvedSessionId };
}

export type KnowledgebaseEditorAction =
  | 'polish'
  | 'continue'
  | 'summarize'
  | 'translate'
  | 'explain'
  | 'fix_grammar'
  | 'shorten'
  | 'expand'
  | 'brainstorm'
  | 'custom';

export interface KnowledgebaseEditorInstructionOptions {
  selectedText?: string;
  customPrompt?: string;
  /** BCP-47 locale of the UI; selects the instruction language. */
  locale?: string;
}

type LocalizedInstruction = Record<Exclude<KnowledgebaseEditorAction, 'custom'>, string>;

const EDITOR_INSTRUCTIONS_ZH: LocalizedInstruction = {
  polish:
    '请润色用户在知识库笔记中选中的文字，保持原意与事实，改善表达、节奏与用词，使其可以直接发布。',
  continue:
    '请基于当前笔记的上下文续写正文，延续已有的人称、语气和结构，不要重复已经写过的内容。',
  summarize:
    '请把用户选中的内容总结为简洁的要点，保留关键事实、数字和结论，不要引入原文没有的信息。',
  translate:
    '请翻译用户选中的内容：原文为中文时翻译为英文，原文为英文时翻译为中文，保留专有名词与格式。',
  explain:
    '请用通俗、准确的语言解释用户选中内容中的概念、术语或难点，必要时给出一个例子。',
  fix_grammar:
    '请修正用户选中文字的错别字、病句、标点和语法问题，保持原意与原有语气。',
  shorten:
    '请在不丢失关键信息的前提下精简用户选中的文字，删掉重复、空话和冗长表达。',
  expand:
    '请扩写用户选中的文字，补充必要的细节、例子或论证，不要编造事实和数据。',
  brainstorm:
    '请围绕当前笔记的主题给出可执行的写作思路，包括切入角度、结构建议和可以展开的要点。',
};

const EDITOR_INSTRUCTIONS_EN: LocalizedInstruction = {
  polish:
    'Polish the text the user selected in this knowledgebase note. Keep the meaning and facts, improve clarity, rhythm, and wording so it is ready to publish.',
  continue:
    'Continue the body of the current note from the existing context. Keep the same person, tone, and structure, and do not repeat what is already written.',
  summarize:
    'Summarize the selected content into concise key points. Keep the essential facts, numbers, and conclusions, and add no information that is not in the source.',
  translate:
    'Translate the selected content: Chinese to English, English to Chinese. Preserve proper nouns and formatting.',
  explain:
    'Explain the concepts, terminology, or difficult points in the selected content in plain, accurate language, with an example when it helps.',
  fix_grammar:
    'Fix typos, faulty sentences, punctuation, and grammar in the selected text while preserving meaning and voice.',
  shorten:
    'Shorten the selected text without losing essential information. Remove repetition, filler, and wordiness.',
  expand:
    'Expand the selected text with necessary detail, examples, or reasoning. Never invent facts or data.',
  brainstorm:
    'Propose actionable writing directions for the current note, including angles, a suggested structure, and points worth developing.',
};

const EDITOR_OUTPUT_RULE_ZH =
  '只输出可以直接插入文档的正文内容，不要输出解释、前言、标题、Markdown 代码围栏或“以下是”之类的引导语。';
const EDITOR_OUTPUT_RULE_EN =
  'Return only the final text that can be inserted into the document. Do not add explanations, preambles, headings, Markdown code fences, or phrases such as "Here is".';

function isEnglishLocale(locale?: string): boolean {
  return typeof locale === 'string' && locale.toLowerCase().startsWith('en');
}

/**
 * Build the instruction half of an editor turn.
 *
 * The selected text itself travels in {@link buildEditorAgentMessage}; this
 * function only states what the agent must do, so the two stay composable.
 */
export function buildEditorAgentInstruction(
  action: KnowledgebaseEditorAction,
  options: KnowledgebaseEditorInstructionOptions = {},
): string {
  const english = isEnglishLocale(options.locale);
  if (action === 'custom') {
    const prompt = options.customPrompt?.trim() ?? '';
    if (english) {
      return `Follow the user's editing request for this knowledgebase note: ${prompt}`;
    }
    return `请按用户对这篇知识库笔记的编辑要求处理：${prompt}`;
  }
  return english ? EDITOR_INSTRUCTIONS_EN[action] : EDITOR_INSTRUCTIONS_ZH[action];
}

/**
 * Build the full user-visible turn message for an editor action.
 *
 * The document itself travels as the turn `systemPrompt` context, so the
 * message carries only the instruction plus the exact selection the transform
 * must apply to.
 */
export function buildEditorAgentMessage(
  action: KnowledgebaseEditorAction,
  options: KnowledgebaseEditorInstructionOptions = {},
): string {
  const english = isEnglishLocale(options.locale);
  const parts = [buildEditorAgentInstruction(action, options)];
  const selected = options.selectedText?.trim() ?? '';
  if (!isBlank(selected)) {
    parts.push(english ? `Selected text:\n"""\n${selected}\n"""` : `选中文本：\n"""\n${selected}\n"""`);
  }
  parts.push(english ? EDITOR_OUTPUT_RULE_EN : EDITOR_OUTPUT_RULE_ZH);
  return parts.join('\n\n');
}

const FENCED_BLOCK = /^```[a-zA-Z0-9_-]*\s*\n([\s\S]*?)\n```$/u;
const LEADING_PREAMBLE =
  /^(?:以下是|下面是|这是|Here is|Here's|Below is)[^\n]*\n+/iu;
const LEADING_LABEL =
  /^(?:润色后|续写|总结|翻译|修改后|优化后|精简后|扩写后)(?:的)?(?:文字|内容|版本|正文|结果)?[:：]\s*/u;

/**
 * Reduce an agent answer to the text that may be placed into a document.
 *
 * Agents sometimes wrap the payload in a single fenced block or prefix it with
 * a one-line preamble. Both are presentation, not content, so they are removed
 * before the editor inserts the result.
 */
export function extractEditableAgentText(raw: string): string {
  let text = raw.trim();
  const fenced = FENCED_BLOCK.exec(text);
  if (fenced?.[1]) {
    text = fenced[1].trim();
  }
  text = text.replace(LEADING_PREAMBLE, '');
  text = text.replace(LEADING_LABEL, '');
  return text.trim();
}

export interface KnowledgebaseAgentCoreSkill {
  id: 'format_layout' | 'optimize_title' | 'insert_highlight' | 'publish_diagnose' | 'deep_rewrite';
  /** i18n key of the chip label in the `mcp` namespace. */
  labelKey: string;
  /** i18n key of the command sent to the agent in the `mcp` namespace. */
  commandKey: string;
}

/**
 * Browser-side core skills mounted into the notes editor.
 *
 * The catalog is static because each skill maps to a named editor capability
 * that is part of this product surface, not to tenant data. The command text is
 * localized through the `mcp` namespace at render time.
 */
export const KNOWLEDGEBASE_AGENT_CORE_SKILLS: readonly KnowledgebaseAgentCoreSkill[] = [
  { id: 'format_layout', labelKey: 'chipStyles', commandKey: 'quickStyles' },
  { id: 'optimize_title', labelKey: 'chipHeadlines', commandKey: 'quickHeadlines' },
  { id: 'insert_highlight', labelKey: 'chipInsert', commandKey: 'quickInsert' },
  { id: 'publish_diagnose', labelKey: 'chipDiagnose', commandKey: 'quickDiagnose' },
  { id: 'deep_rewrite', labelKey: 'chipRewrite', commandKey: 'quickRewrite' },
];
