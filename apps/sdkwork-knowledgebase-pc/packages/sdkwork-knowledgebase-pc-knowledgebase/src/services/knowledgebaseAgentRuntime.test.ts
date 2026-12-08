import { beforeEach, describe, expect, it, vi } from 'vitest';
import {
  KnowledgebaseErrorCodes,
  type SdkworkAgentsAppClient,
} from 'sdkwork-knowledgebase-pc-core';

const {
  ensureWritingAgentSession,
  streamWritingAgentTurn,
  listWritingAgents,
} = vi.hoisted(() => ({
  ensureWritingAgentSession: vi.fn(),
  streamWritingAgentTurn: vi.fn(),
  listWritingAgents: vi.fn(),
}));

vi.mock('./writingAgentService', () => ({
  ensureWritingAgentSession,
  streamWritingAgentTurn,
  listWritingAgents,
}));

import {
  buildEditorAgentMessage,
  extractEditableAgentText,
  forgetKnowledgebaseAgentSession,
  KNOWLEDGEBASE_AGENT_CORE_SKILLS,
  loadWritingAgentCatalog,
  resolveAgentDefinition,
  resetKnowledgebaseAgentRuntimeState,
  resolveDefaultWritingAgent,
  resolveEditorWritingAgent,
  runKnowledgebaseAgentTurn,
  type KnowledgebaseAgentTurnInput,
} from './knowledgebaseAgentRuntime';
import type { WritingAgent } from './writingAgentService';

const client = {} as SdkworkAgentsAppClient;

function agentRecord(profile: Record<string, unknown>) {
  return {
    id: 'row-agent',
    tenantId: '100001',
    organizationId: '0',
    ownerUserId: '1',
    agentId: 'agent.writing.editor',
    code: 'writing-editor',
    displayName: '责任编辑',
    description: null,
    manifest: {},
    managementProfile: profile,
    implementationType: 'sdkwork-native',
    status: 'active',
    visibility: 'public',
    tags: [],
    allowedRoleCodes: [],
    version: '0',
    createdAt: '2026-11-01T00:00:00.000Z',
    updatedAt: '2026-11-01T00:00:00.000Z',
  };
}

function definitionClient(options: {
  agent?: Record<string, unknown>;
  skills?: string;
  reject?: boolean;
} = {}) {
  const retrieve = vi.fn(async () => {
    if (options.reject) throw new Error('agent read failed');
    return agentRecord(options.agent ?? {});
  });
  const toolkitRetrieve = vi.fn(async () => {
    if (options.reject) throw new Error('toolkit read failed');
    return { agentId: 'agent.writing.editor', tools: [], skills: [], assembledSystemPrompt: options.skills };
  });
  return {
    client: { ai: { agents: { retrieve, toolkit: { retrieve: toolkitRetrieve } } } } as unknown as SdkworkAgentsAppClient,
    retrieve,
    toolkitRetrieve,
  };
}

function agent(code: string): WritingAgent {
  return {
    agentId: `agent.writing.${code}`,
    code,
    name: code,
    description: '',
    suggestedPrompts: [],
    tags: [],
  };
}

const editorAgent = agent('writing-editor');
const articleAgent = agent('writing-article-writer');

function turnInput(overrides: Partial<KnowledgebaseAgentTurnInput> = {}): KnowledgebaseAgentTurnInput {
  return {
    agent: editorAgent,
    surface: 'editor',
    message: '润色选中的文字',
    document: {
      documentId: 'doc-1',
      title: '第一章',
      content: '夜色落在城墙上。',
    },
    ...overrides,
  };
}

beforeEach(() => {
  resetKnowledgebaseAgentRuntimeState();
  vi.clearAllMocks();
  streamWritingAgentTurn.mockResolvedValue({ content: '润色结果', toolCalls: [], citations: [] });
});

describe('system writing agent resolution', () => {
  it('prefers the conversation default for the panel and the editor default for inline work', () => {
    const agents = [agent('writing-novelist'), articleAgent, editorAgent];

    expect(resolveDefaultWritingAgent(agents)?.code).toBe('writing-article-writer');
    expect(resolveEditorWritingAgent(agents)?.code).toBe('writing-editor');
  });

  it('falls back to the first catalog entry when the preferred agent is absent', () => {
    const agents = [agent('writing-novelist')];

    expect(resolveDefaultWritingAgent(agents)?.code).toBe('writing-novelist');
    expect(resolveDefaultWritingAgent([])).toBeNull();
  });
});

describe('writing agent catalog cache', () => {
  it('serves repeated reads from the cache and refreshes when forced', async () => {
    listWritingAgents.mockResolvedValue([editorAgent]);

    await loadWritingAgentCatalog({ client });
    await loadWritingAgentCatalog({ client });
    expect(listWritingAgents).toHaveBeenCalledTimes(1);

    await loadWritingAgentCatalog({ forceRefresh: true, client });
    expect(listWritingAgents).toHaveBeenCalledTimes(2);
  });
});

describe('complete agent definition resolution', () => {
  it('fills a missing profile prompt and model from one agent read and merges the skill gate', async () => {
    const { client: definitionSdk, retrieve, toolkitRetrieve } = definitionClient({
      agent: {
        systemPrompt: '你是责任编辑。',
        model: 'model.deepseek-deepseek-v4-pro',
      },
      skills: '交付前检查事实与引用。',
    });

    const definition = await resolveAgentDefinition(editorAgent, definitionSdk);

    expect(definition.systemPrompt).toBe('你是责任编辑。');
    expect(definition.model).toBe('model.deepseek-deepseek-v4-pro');
    expect(definition.skillPrompt).toBe('交付前检查事实与引用。');
    expect(retrieve).toHaveBeenCalledTimes(1);
    expect(toolkitRetrieve).toHaveBeenCalledTimes(1);
  });

  it('does not re-read the agent definition inside the cache window', async () => {
    const { client: definitionSdk, retrieve, toolkitRetrieve } = definitionClient({
      agent: { systemPrompt: 'AGENT', model: 'model.x' },
    });

    await resolveAgentDefinition(editorAgent, definitionSdk);
    await resolveAgentDefinition(editorAgent, definitionSdk);

    expect(retrieve).toHaveBeenCalledTimes(1);
    expect(toolkitRetrieve).toHaveBeenCalledTimes(1);
  });

  it('skips the agent read when the catalog already carries the definition', async () => {
    const { client: definitionSdk, retrieve, toolkitRetrieve } = definitionClient({
      skills: 'SKILL',
    });

    const definition = await resolveAgentDefinition(
      { ...editorAgent, systemPrompt: 'AGENT', model: 'model.x' },
      definitionSdk,
    );

    expect(definition.systemPrompt).toBe('AGENT');
    expect(definition.model).toBe('model.x');
    expect(definition.skillPrompt).toBe('SKILL');
    expect(retrieve).not.toHaveBeenCalled();
    expect(toolkitRetrieve).toHaveBeenCalledTimes(1);
  });

  it('degrades gracefully when the agent read and toolkit read both fail', async () => {
    const { client: definitionSdk, retrieve } = definitionClient({ reject: true });

    await expect(resolveAgentDefinition(editorAgent, definitionSdk)).resolves.toMatchObject({});
    // A failed read must not be cached as a definition-less agent.
    await resolveAgentDefinition(editorAgent, definitionSdk);
    expect(retrieve).toHaveBeenCalledTimes(2);
  });
});

describe('agent turn session continuity', () => {
  it('reuses the document lease for the next editor turn', async () => {
    ensureWritingAgentSession.mockResolvedValue('session-1');

    const first = await runKnowledgebaseAgentTurn(turnInput(), {}, client);
    expect(first.sessionId).toBe('session-1');
    expect(ensureWritingAgentSession).toHaveBeenLastCalledWith(
      expect.objectContaining({
        agentId: editorAgent.agentId,
        sourceContextKind: 'note',
        sourceContextId: 'doc-1',
        title: '第一章',
      }),
      client,
    );

    await runKnowledgebaseAgentTurn(turnInput(), {}, client);
    expect(ensureWritingAgentSession).toHaveBeenLastCalledWith(
      expect.objectContaining({ sessionId: 'session-1' }),
      client,
    );
  });

  it('starts a fresh session after the surface lease is forgotten', async () => {
    ensureWritingAgentSession.mockResolvedValue('session-1');
    await runKnowledgebaseAgentTurn(turnInput(), {}, client);

    forgetKnowledgebaseAgentSession('editor', 'doc-1');

    ensureWritingAgentSession.mockResolvedValue('session-2');
    await runKnowledgebaseAgentTurn(turnInput(), {}, client);
    const lastInput = ensureWritingAgentSession.mock.calls.at(-1)?.[0] as Record<string, unknown>;
    expect(lastInput).not.toHaveProperty('sessionId');
  });

  it('honours an explicit panel session instead of the surface lease', async () => {
    ensureWritingAgentSession.mockResolvedValue('session-panel');

    const outcome = await runKnowledgebaseAgentTurn(
      turnInput({ surface: 'panel', sessionId: 'session-explicit', document: { documentId: 'doc-1' } }),
      {},
      client,
    );

    expect(outcome.sessionId).toBe('session-panel');
    expect(ensureWritingAgentSession).toHaveBeenLastCalledWith(
      expect.objectContaining({ sessionId: 'session-explicit' }),
      client,
    );
  });

  it('treats an explicit null panel session as a fresh thread', async () => {
    ensureWritingAgentSession.mockResolvedValue('session-panel');
    const panelInput = turnInput({ surface: 'panel', sessionId: null, document: { documentId: 'doc-1' } });

    await runKnowledgebaseAgentTurn(panelInput, {}, client);
    await runKnowledgebaseAgentTurn(panelInput, {}, client);

    expect(ensureWritingAgentSession).toHaveBeenNthCalledWith(
      1,
      expect.not.objectContaining({ sessionId: expect.anything() }),
      client,
    );
    expect(ensureWritingAgentSession).toHaveBeenNthCalledWith(
      2,
      expect.not.objectContaining({ sessionId: expect.anything() }),
      client,
    );
  });

  it('passes the document as turn context and rejects a blank message', async () => {
    ensureWritingAgentSession.mockResolvedValue('session-1');
    await runKnowledgebaseAgentTurn(turnInput(), {}, client);
    expect(streamWritingAgentTurn).toHaveBeenLastCalledWith(
      expect.objectContaining({
        message: '润色选中的文字',
        context: expect.objectContaining({ title: '第一章', content: '夜色落在城墙上。' }),
      }),
      {},
      client,
    );

    await expect(
      runKnowledgebaseAgentTurn(turnInput({ message: '   ' }), {}, client),
    ).rejects.toMatchObject({ code: KnowledgebaseErrorCodes.MESSAGE_REQUIRED });
  });

  it('carries the resolved agent definition, skill gate, and model on the turn', async () => {
    const { client: definitionSdk } = definitionClient({
      agent: { systemPrompt: 'AGENT-DEFINITION', model: 'model.agent' },
      skills: 'SKILL-GATE',
    });
    ensureWritingAgentSession.mockResolvedValue('session-1');

    await runKnowledgebaseAgentTurn(turnInput(), {}, definitionSdk);

    expect(streamWritingAgentTurn).toHaveBeenLastCalledWith(
      expect.objectContaining({
        systemPrompt: 'AGENT-DEFINITION',
        skillPrompt: 'SKILL-GATE',
        model: 'model.agent',
        context: expect.objectContaining({ title: '第一章', content: '夜色落在城墙上。' }),
      }),
      {},
      definitionSdk,
    );
  });

  it('forwards attached document references into the turn context', async () => {
    ensureWritingAgentSession.mockResolvedValue('session-1');

    await runKnowledgebaseAgentTurn(
      turnInput({
        document: {
          documentId: 'doc-1',
          title: '第一章',
          content: '夜色落在城墙上。',
          references: ['参考笔记 A', '参考笔记 B'],
        },
      }),
      {},
      client,
    );

    expect(streamWritingAgentTurn).toHaveBeenLastCalledWith(
      expect.objectContaining({
        context: expect.objectContaining({ references: ['参考笔记 A', '参考笔记 B'] }),
      }),
      {},
      client,
    );
  });
});

describe('editor agent instructions', () => {
  it('publishes five uniquely identified core skills for the editor panel', () => {
    expect(KNOWLEDGEBASE_AGENT_CORE_SKILLS).toHaveLength(5);
    const ids = KNOWLEDGEBASE_AGENT_CORE_SKILLS.map((skill) => skill.id);
    expect(new Set(ids).size).toBe(5);
    expect(KNOWLEDGEBASE_AGENT_CORE_SKILLS.every((skill) => skill.labelKey && skill.commandKey)).toBe(true);
  });

  it('localizes the instruction, carries the selection, and constrains the output', () => {
    const message = buildEditorAgentMessage('polish', {
      selectedText: '夜色落在城墙上。',
      locale: 'zh-CN',
    });

    expect(message).toContain('润色');
    expect(message).toContain('夜色落在城墙上。');
    expect(message).toContain('只输出可以直接插入文档的正文内容');
  });

  it('builds a custom English instruction from the user request', () => {
    const message = buildEditorAgentMessage('custom', {
      customPrompt: 'Make it shorter and more formal',
      locale: 'en-US',
    });

    expect(message).toContain("user's editing request");
    expect(message).toContain('Make it shorter and more formal');
    expect(message).toContain('Return only the final text');
  });
});

describe('extracting editable agent text', () => {
  it('strips a single fenced block and a leading preamble', () => {
    expect(extractEditableAgentText('```markdown\n新的正文\n```')).toBe('新的正文');
    expect(extractEditableAgentText('以下是润色后的文字：\n\n新的正文')).toBe('新的正文');
  });

  it('keeps plain text untouched', () => {
    expect(extractEditableAgentText('  普通正文  ')).toBe('普通正文');
  });
});
