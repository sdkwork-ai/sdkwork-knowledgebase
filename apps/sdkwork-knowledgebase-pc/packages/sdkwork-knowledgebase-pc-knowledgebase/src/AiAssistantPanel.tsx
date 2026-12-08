import React, { useState, useRef, useEffect } from 'react';
import { isBlank } from '@sdkwork/utils';
import { Sparkles, X, Loader2, File, Check, CheckCircle2, CircleAlert, BookOpen, ChevronDown, PenTool } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import { DocumentMeta, FolderNode } from './services/document';
import type { McpToolCall } from './services/mcpAgent';
import {
  KnowledgebaseAppError,
  KnowledgebaseErrorCodes,
  accountScopedStorageKey,
  KNOWLEDGEBASE_ACCOUNT_SCOPED_STORAGE_KEYS,
  resolveUserFacingErrorMessage,
  type ErrorTranslateFn,
  type KnowledgeAgentChatCitation,
} from 'sdkwork-knowledgebase-pc-core';
import DOMPurify from 'dompurify';
import { marked } from 'marked';
import { AiAssistantInput } from './AiAssistantInput';
import { AgentSelectorModal } from './AgentSelectorModal';
import {
  KNOWLEDGEBASE_AGENT_CORE_SKILLS,
  loadWritingAgentCatalog,
  resolveDefaultWritingAgent,
  runKnowledgebaseAgentTurn,
} from './services/knowledgebaseAgentRuntime';
import { reduceWritingAgentToolEvent, type WritingAgent } from './services/writingAgentService';
import {
  isKnowledgebaseWorkspaceAiEnabled,
  type KnowledgebaseWorkspaceMode,
} from './workspaceMode';

export interface ChatMessage {
  role: 'user' | 'assistant';
  content: string;
  /** True when the bubble is a failure notice, not agent output. */
  isError?: boolean;
  references?: DocumentMeta[];
  toolCalls?: McpToolCall[];
  citations?: KnowledgeAgentChatCitation[];
}

export interface AiAssistantPanelProps {
  aiWidth: number;
  isDraggingAi: boolean;
  onMouseDownDrag: () => void;
  onClose: () => void;
  docContent?: string;
  docs?: (FolderNode | DocumentMeta)[];
  activeDoc?: DocumentMeta | null;
  activeKbId?: string;
  headerHeightClass?: string;
  selectedArticle?: any;
  workspaceMode?: KnowledgebaseWorkspaceMode;
  /**
   * Apply an assistant reply to the open document. Absent on surfaces that do
   * not own an editable document (for example the WeChat publish preview).
   */
  onApplyAssistantText?: (text: string, mode: 'insert' | 'replace') => void;
}

/**
 * Persisted per-browser choice so the notes panel remembers the writing agent.
 *
 * Agents are tenant-owned server rows, so the choice is account-scoped: the next
 * account must not address an agent (or read its name) from the previous one.
 */
const WRITING_AGENT_STORAGE_KEY = KNOWLEDGEBASE_ACCOUNT_SCOPED_STORAGE_KEYS.writingAgent;

function writingAgentStorageKey(): string {
  return accountScopedStorageKey(WRITING_AGENT_STORAGE_KEY);
}

function readStoredWritingAgent(): WritingAgent | null {
  if (typeof window === 'undefined') {
    return null;
  }
  try {
    const raw = window.localStorage.getItem(writingAgentStorageKey());
    if (!raw) {
      return null;
    }
    const parsed = JSON.parse(raw) as Partial<WritingAgent>;
    if (!parsed || typeof parsed.agentId !== 'string' || typeof parsed.name !== 'string') {
      return null;
    }
    return {
      agentId: parsed.agentId,
      code: typeof parsed.code === 'string' ? parsed.code : parsed.agentId,
      name: parsed.name,
      description: typeof parsed.description === 'string' ? parsed.description : '',
      ...(typeof parsed.iconName === 'string' ? { iconName: parsed.iconName } : {}),
      ...(typeof parsed.color === 'string' ? { color: parsed.color } : {}),
      suggestedPrompts: Array.isArray(parsed.suggestedPrompts)
        ? parsed.suggestedPrompts.filter((value): value is string => typeof value === 'string')
        : [],
      ...(typeof parsed.welcomeMessage === 'string' ? { welcomeMessage: parsed.welcomeMessage } : {}),
      tags: Array.isArray(parsed.tags)
        ? parsed.tags.filter((value): value is string => typeof value === 'string')
        : [],
    };
  } catch {
    return null;
  }
}

function persistWritingAgent(agent: WritingAgent | null): void {
  if (typeof window === 'undefined') {
    return;
  }
  try {
    if (!agent) {
      window.localStorage.removeItem(writingAgentStorageKey());
      return;
    }
    // The definition (system prompt and model) is tenant-owned server data and
    // is re-read from the catalog; the browser only remembers the choice.
    const { systemPrompt: _systemPrompt, model: _model, ...persisted } = agent;
    void _systemPrompt;
    void _model;
    window.localStorage.setItem(writingAgentStorageKey(), JSON.stringify(persisted));
  } catch {
    // Storage can be unavailable in hardened browsers; the in-memory choice still works.
  }
}

export function AiAssistantPanel({
  aiWidth, isDraggingAi, onMouseDownDrag, onClose, docContent, docs = [], activeDoc, activeKbId,
  headerHeightClass = 'h-[40px]', workspaceMode = 'standard',
  onApplyAssistantText,
}: AiAssistantPanelProps) {
  const { t } = useTranslation(['editor', 'mcp', 'errors']);
  const aiEnabled = isKnowledgebaseWorkspaceAiEnabled(workspaceMode);
  const [messages, setMessages] = useState<ChatMessage[]>([]);
  const [inputValue, setInputValue] = useState('');
  const [isTyping, setIsTyping] = useState(false);
  const scrollRef = useRef<HTMLDivElement>(null);
  const [isDocSelectorOpen, setIsDocSelectorOpen] = useState(false);
  const [selectedReferences, setSelectedReferences] = useState<DocumentMeta[]>([]);
  const [selectedAgent, setSelectedAgent] = useState<WritingAgent | null>(() => readStoredWritingAgent());
  const [isAgentPickerOpen, setIsAgentPickerOpen] = useState(false);
  // Monotonic generation id: bumping it invalidates any in-flight generation so "stop"
  // really stops the streamed reply from appending stale content.
  const generationSeqRef = useRef(0);
  // The Agents app-api owns the durable session; the panel only keeps its id.
  const agentSessionRef = useRef<string | null>(null);

  useEffect(() => {
    // Clear references when switching knowledge base
    setSelectedReferences([]);
  }, [activeKbId]);

  useEffect(() => {
    persistWritingAgent(selectedAgent);
  }, [selectedAgent]);

  useEffect(() => {
    if (!aiEnabled) {
      return undefined;
    }
    let cancelled = false;
    void (async () => {
      try {
        const agents = await loadWritingAgentCatalog();
        if (cancelled) {
          return;
        }
        // Adopt the system default when the browser has no choice yet, or when
        // the stored agent is not part of this tenant's catalog any more.
        setSelectedAgent((previous) => {
          if (previous) {
            const current = agents.find((agent) => agent.agentId === previous.agentId);
            if (current) {
              return current;
            }
          }
          return resolveDefaultWritingAgent(agents);
        });
      } catch {
        // Agents app API unavailable: the panel keeps the Knowledgebase RAG
        // fallback instead of blocking the conversation surface.
      }
    })();
    return () => {
      cancelled = true;
    };
  }, [aiEnabled]);

  useEffect(() => {
    // One agent session is scoped to the open note; switching documents starts a
    // clean agent thread so note A's context never leaks into note B's draft.
    if (!selectedAgent) {
      return;
    }
    agentSessionRef.current = null;
    setMessages([]);
    // `selectedAgent` is intentionally omitted: switching agents already resets
    // the thread, and this effect only reacts to the open document changing.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [activeDoc?.id]);

  useEffect(() => {
    if (scrollRef.current) {
      scrollRef.current.scrollTop = scrollRef.current.scrollHeight;
    }
  }, [messages, isTyping]);

  if (!aiEnabled) {
    return null;
  }

  const appendRequestError = (error: unknown) => {
    const content = resolveUserFacingErrorMessage(
      error,
      t as unknown as ErrorTranslateFn,
    );
    setMessages(prev => [...prev, { role: 'assistant', content, isError: true }]);
  };

  const selectAgent = (agent: WritingAgent) => {
    setSelectedAgent(agent);
    setIsAgentPickerOpen(false);
    // A transcript and session belong to one agent; switching starts clean.
    agentSessionRef.current = null;
    setMessages([]);
  };

  const updateLastAssistantMessage = (
    updater: (message: ChatMessage) => ChatMessage,
  ) => {
    setMessages(prev => {
      if (prev.length === 0) {
        return prev;
      }
      const last = prev[prev.length - 1];
      if (last.role !== 'assistant') {
        return prev;
      }
      const copy = prev.slice();
      copy[copy.length - 1] = updater(last);
      return copy;
    });
  };

  const sendToWritingAgent = async (userMessage: string, references: DocumentMeta[]) => {
    const agent = selectedAgent;
    if (!agent) {
      return;
    }
    const generation = ++generationSeqRef.current;
    setMessages(prev => [...prev, { role: 'assistant', content: '' }]);
    try {
      const result = await runKnowledgebaseAgentTurn({
        agent,
        surface: 'panel',
        sessionId: agentSessionRef.current,
        message: userMessage,
        document: {
          documentId: activeDoc?.id ?? null,
          ...(activeDoc?.title ? { title: activeDoc.title } : {}),
          ...(docContent ? { content: docContent } : {}),
          ...(references.length > 0
            ? { references: references.map((reference) => reference.title) }
            : {}),
        },
      }, {
        onDelta: (delta) => {
          if (generation !== generationSeqRef.current) {
            return;
          }
          updateLastAssistantMessage(message => ({
            ...message,
            content: message.content + delta,
          }));
        },
        onToolEvent: (event) => {
          if (generation !== generationSeqRef.current) {
            return;
          }
          updateLastAssistantMessage(message => ({
            ...message,
            toolCalls: reduceWritingAgentToolEvent(message.toolCalls ?? [], event),
          }));
        },
      });
      agentSessionRef.current = result.sessionId;
      if (generation !== generationSeqRef.current) {
        return;
      }
      updateLastAssistantMessage(message => ({
        ...message,
        content: result.content || message.content,
        toolCalls: result.toolCalls,
        citations: result.citations,
      }));
    } catch (error) {
      if (generation !== generationSeqRef.current) {
        return;
      }
      const errorText = resolveUserFacingErrorMessage(
        error,
        t as unknown as ErrorTranslateFn,
      );
      updateLastAssistantMessage(message => ({
        ...message,
        content: message.content
          ? `${message.content}\n\n> ${errorText}`
          : errorText,
        isError: message.content.length === 0,
      }));
    } finally {
      if (generation === generationSeqRef.current) {
        setIsTyping(false);
      }
    }
  };

  /**
   * Every panel turn runs through the Agents app SDK. When no writing agent
   * could be resolved, the panel fails closed with the typed unavailable error
   * instead of silently switching to a non-agent Knowledgebase chat path.
   */
  const handleDefaultSend = async (userMessage: string, references: DocumentMeta[]) => {
    if (!selectedAgent) {
      setIsTyping(false);
      appendRequestError(new KnowledgebaseAppError(KnowledgebaseErrorCodes.API_UNAVAILABLE_AGENTS));
      return;
    }
    await sendToWritingAgent(userMessage, references);
  };

  const dispatchSend = (userMessage: string, currentRefs: DocumentMeta[]) => {
    const trimmed = userMessage.trim();
    if (isBlank(trimmed)) {
      return;
    }
    setMessages(prev => [...prev, { role: 'user', content: trimmed, references: currentRefs }]);
    setIsTyping(true);
    void handleDefaultSend(trimmed, currentRefs);
  };

  const handleAbort = () => {
    // Invalidate the in-flight generation; the completed response is discarded so the
    // assistant reply really stops instead of resuming after the user pressed stop.
    generationSeqRef.current += 1;
    setIsTyping(false);
    // Drop the empty placeholder bubble a stop can leave behind.
    setMessages(prev => prev.filter((message, index) => (
      !(index === prev.length - 1 && message.role === 'assistant' && isBlank(message.content))
    )));
  };

  const handleSend = async () => {
    if (isBlank(inputValue) || isTyping) return;

    const userMessage = inputValue.trim();
    const currentRefs = [...selectedReferences];
    setInputValue('');
    setSelectedReferences([]);
    dispatchSend(userMessage, currentRefs);
  };

  const handleSuggestion = (prompt: string) => {
    if (isTyping) {
      return;
    }
    dispatchSend(prompt, []);
  };

  const handleKeyDown = (e: React.KeyboardEvent<HTMLTextAreaElement>) => {
    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault();
      handleSend();
    }
  };

  // Helper to extract flat list of non-folder docs
  const extractFlatDocs = (items: (FolderNode | DocumentMeta)[]): DocumentMeta[] => {
    let result: DocumentMeta[] = [];
    for (const item of items) {
      if (item.type === 'folder') {
        if ((item as FolderNode).children) {
           result = [...result, ...extractFlatDocs((item as FolderNode).children)];
        }
      } else {
        result.push(item as DocumentMeta);
      }
    }
    return result;
  };

  const flatDocs = extractFlatDocs(docs);

  const toggleReference = (doc: DocumentMeta) => {
    setSelectedReferences(prev => {
      if (prev.find(d => d.id === doc.id)) {
        return prev.filter(d => d.id !== doc.id);
      }
      return [...prev, doc];
    });
  };

  const formatMessageContent = (content: string) => {
    try {
      const rawHtml = marked.parse(content, { async: false }) as string;
      return { __html: DOMPurify.sanitize(rawHtml) };
    } catch {
      return { __html: DOMPurify.sanitize(content) };
    }
  };

  const agentWelcomeText = selectedAgent
    ? (selectedAgent.welcomeMessage || selectedAgent.description)
    : null;

  return (
    <div 
      className="flex flex-col bg-[#fafafa] dark:bg-[var(--color-kb-editor)] border-l border-zinc-200/80 dark:border-[var(--color-kb-panel-border)] relative flex-shrink-0 shadow-[-8px_0_24px_-12px_rgba(0,0,0,0.08)] z-30"
      style={{ width: `${aiWidth}px` }}
      data-testid="knowledgebase-pc-ai-panel"
    >
      {/* Resize Handle */}
      <div 
        className="absolute left-0 top-0 bottom-0 w-1 cursor-col-resize hover:bg-[var(--color-kb-accent)]/50 transition-colors z-20 group -ml-[2px]"
        onMouseDown={onMouseDownDrag}
      >
        <div className={`absolute top-1/2 -translate-y-1/2 left-1/2 -translate-x-1/2 w-[3px] h-12 rounded-full transition-colors opacity-0 group-hover:opacity-100 ${isDraggingAi ? 'bg-[var(--color-kb-accent)] opacity-100' : 'bg-[var(--color-kb-accent)]/80'}`}></div>
      </div>
      
      <div className={`${headerHeightClass} border-b border-[var(--color-kb-panel-border)]/80 bg-[var(--color-kb-editor)]/95 dark:bg-[var(--color-kb-panel)] flex items-center justify-between px-3 shrink-0 select-none backdrop-blur-md z-30 shadow-sm relative gap-2`}>
        <button
          type="button"
          onClick={() => setIsAgentPickerOpen(true)}
          title={t('selectWritingAgent', { defaultValue: '选择写作智能体' })}
          className="flex min-w-0 items-center gap-1.5 rounded-md border border-transparent px-1.5 py-1 text-[var(--color-kb-text)] transition-colors hover:border-[var(--color-kb-panel-border)] hover:bg-[var(--color-kb-panel-hover)]"
        >
          {selectedAgent ? (
            <span
              className="h-2 w-2 shrink-0 rounded-full"
              style={{ backgroundColor: selectedAgent.color ?? 'var(--color-kb-accent)' }}
            />
          ) : (
            <Sparkles size={12} className="shrink-0 text-[var(--color-kb-accent)]" />
          )}
          <span className="max-w-[150px] truncate text-[12px] font-semibold">
            {selectedAgent?.name ?? t('selectWritingAgent', { defaultValue: '选择写作智能体' })}
          </span>
          <ChevronDown size={12} className="shrink-0 text-[var(--color-kb-text-muted)]" />
        </button>

        <div className="flex items-center gap-1">
          <button
            type="button"
            onClick={onClose} 
            className="text-zinc-400 dark:text-[var(--color-kb-text-muted)] hover:text-red-500 hover:bg-red-50 dark:hover:text-red-500 dark:hover:bg-red-500/10 p-1 rounded-md transition-all active:scale-95 border border-transparent"
            title={t('closeAiAssistant', { ns: 'mcp' }) || '关闭AI助手'}
          >
            <X size={14} strokeWidth={2.5} />
          </button>
        </div>
      </div>
      
      <div className="flex-1 min-h-0 search-theme-scrollbar p-4 space-y-4" ref={scrollRef}>
        {messages.length === 0 && (
          <div className="flex flex-col space-y-1.5">
            <div className="text-xs text-zinc-400 dark:text-[var(--color-kb-text-muted)] text-center mb-2 font-medium">{t('aiGreetingTime')}</div>
            <div className="flex justify-start mb-2">
               <div className="bg-white dark:bg-[var(--color-kb-panel-hover)] border-2 border-zinc-200/80 dark:border-[var(--color-kb-panel-border)]/50 rounded-3xl p-5 text-sm text-zinc-800 dark:text-[var(--color-kb-text)] w-full break-words shadow-sm relative overflow-hidden group">
                <div className="absolute top-0 right-0 -mr-6 -mt-6 w-24 h-24 bg-indigo-50 dark:bg-indigo-500/5 rounded-full blur-[20px] transition-all group-hover:bg-indigo-100/80 dark:group-hover:bg-indigo-500/10"></div>
                
                <div className="relative z-10">
                  {selectedAgent ? (
                    <>
                      <div className="mb-2 flex items-center gap-2">
                        <span
                          className="flex h-7 w-7 items-center justify-center rounded-lg border border-[var(--color-kb-panel-border)]"
                          style={selectedAgent.color ? { color: selectedAgent.color } : undefined}
                        >
                          <PenTool size={14} />
                        </span>
                        <span className="font-semibold">{selectedAgent.name}</span>
                      </div>
                      <div className="markdown-body text-[13px] leading-relaxed" dangerouslySetInnerHTML={formatMessageContent(agentWelcomeText ?? '')} />
                    </>
                  ) : (
                    <>
                      <div className="markdown-body font-medium leading-relaxed" dangerouslySetInnerHTML={formatMessageContent(t('aiGreetingText'))} />
                      <ul className="list-disc pl-5 mt-3 space-y-2 text-[13px] font-medium text-zinc-500 dark:text-[var(--color-kb-text-muted)] mb-4 marker:text-indigo-300 dark:marker:text-indigo-600">
                        <li>{t('aiHelpSummarize')}</li>
                        <li>{t('aiHelpWrite')}</li>
                        <li>{t('aiHelpAsk')}</li>
                        <li>{t('aiHelpGenerate')}</li>
                      </ul>
                    </>
                  )}
                </div>

                <div className="h-px bg-zinc-100 dark:bg-[var(--color-kb-panel-border)]/50 my-4 relative z-10"></div>
                <div className="space-y-3 relative z-10">
                  {selectedAgent && (
                    <div className="space-y-2">
                      <span className="text-[11px] font-extrabold text-indigo-500 dark:text-[var(--color-kb-text-muted)] tracking-wider flex items-center gap-1">
                        <Sparkles size={12} strokeWidth={2.5} /> {t('writingAgentSuggestions', { defaultValue: '试试这样问' })}
                      </span>
                      <div className="flex flex-wrap gap-2.5">
                        {(selectedAgent.suggestedPrompts.length > 0
                          ? selectedAgent.suggestedPrompts
                          : [
                              t('writingAgentDefaultPrompt', { defaultValue: '帮我续写当前文档' }),
                              t('writingAgentDefaultPolish', { defaultValue: '润色选中的段落' }),
                              t('writingAgentDefaultOutline', { defaultValue: '为这篇文档生成大纲' }),
                            ]).map((prompt) => (
                          <button
                            key={prompt}
                            type="button"
                            onClick={() => handleSuggestion(prompt)}
                            disabled={isTyping}
                            className="px-3.5 py-1.5 text-[12px] font-medium bg-[#fafafa] dark:bg-[var(--color-kb-editor)] border border-zinc-200/80 dark:border-[var(--color-kb-panel-border)] text-zinc-600 dark:text-[var(--color-kb-text)] rounded-full transition-all hover:border-[var(--color-kb-accent)] hover:text-[var(--color-kb-accent)] disabled:cursor-not-allowed disabled:opacity-60"
                          >
                            {prompt}
                          </button>
                        ))}
                      </div>
                    </div>
                  )}
                  <div className="space-y-2">
                    <span className="text-[11px] font-extrabold text-indigo-500 dark:text-[var(--color-kb-text-muted)] tracking-wider flex items-center gap-1">
                      <Sparkles size={12} strokeWidth={2.5} /> {t('coreSkills', { ns: 'mcp' })}
                    </span>
                    <div className="flex flex-wrap gap-2.5">
                      {KNOWLEDGEBASE_AGENT_CORE_SKILLS.map((skill) => (
                        <button
                          key={skill.id}
                          type="button"
                          // Skills run as real agent turns against the open document;
                          // they are disabled only while a turn is already streaming.
                          onClick={() => handleSuggestion(t(skill.commandKey, { ns: 'mcp' }))}
                          disabled={isTyping}
                          className="px-3.5 py-1.5 text-[12px] font-bold bg-[#fafafa] dark:bg-[var(--color-kb-editor)] border border-zinc-200/80 dark:border-[var(--color-kb-panel-border)] text-zinc-600 dark:text-[var(--color-kb-text)] rounded-full transition-all hover:border-[var(--color-kb-accent)] hover:text-[var(--color-kb-accent)] disabled:cursor-not-allowed disabled:opacity-60"
                        >
                          {t(skill.labelKey, { ns: 'mcp' })}
                        </button>
                      ))}
                    </div>
                  </div>
                </div>
              </div>
            </div>
          </div>
        )}

        {messages.map((msg, idx) => (
          <div key={idx} className={`flex mb-4 animate-in slide-in-from-bottom-2 ${msg.role === 'user' ? 'justify-end' : 'justify-start'}`}>
             <div className={`flex flex-col ${msg.role === 'user' ? 'items-end max-w-[92%]' : 'items-start w-full'}`}>
                {msg.references && msg.references.length > 0 && (
                   <div className="flex flex-wrap gap-1 mb-1 justify-end">
                      {msg.references.map(ref => (
                         <div key={ref.id} className="flex items-center text-[10px] uppercase font-bold bg-indigo-50/50 dark:bg-[var(--color-kb-panel-hover)] border border-indigo-100 dark:border-[var(--color-kb-panel-border)] text-indigo-500 dark:text-[var(--color-kb-text-muted)] px-1.5 py-0.5 rounded shadow-sm">
                            <File size={10} className="mr-1 opacity-70" />
                            <span className="truncate max-w-[120px]">{ref.title}</span>
                         </div>
                      ))}
                   </div>
                )}
                <div 
                  className={`rounded-2xl p-3.5 text-sm break-words flex flex-col shadow-sm ${msg.role === 'user' ? 'bg-[var(--color-kb-accent)] text-white font-medium shadow-indigo-500/20' : 'w-full bg-white dark:bg-[var(--color-kb-panel-hover)] border border-zinc-200/80 dark:border-[var(--color-kb-panel-border)]/55 text-zinc-800 dark:text-[var(--color-kb-text)] rounded-tl-sm markdown-body'} ${msg.role === 'assistant' ? 'whitespace-normal' : 'whitespace-pre-wrap'}`}
                  dangerouslySetInnerHTML={msg.role === 'assistant' ? formatMessageContent(msg.content) : undefined}
                >
                   {msg.role === 'user' ? msg.content : undefined}
                </div>

                {/* MCP Tool Calls Terminal display */}
                {msg.role === 'assistant' && msg.toolCalls && msg.toolCalls.length > 0 && (
                  <div className="w-full mt-2 space-y-1.5">
                    {msg.toolCalls.map((tc, tcIdx) => {
                      const toolNameMap: Record<string, string> = {
                        search_knowledge_base: t('tool_search_kb', { defaultValue: '检索相关文档与知识' }),
                        write_to_note: t('tool_write_note', { defaultValue: '提炼结构化信息并写入文档' }),
                        analyze_intent: t('tool_analyze_intent', { defaultValue: '分析上下文与意图' }),
                        insert_content: t('tool_insert_content', { defaultValue: '执行正文内容的追加与修改' }),
                        search_notes: t('tool_search_notes', { defaultValue: '检索知识库笔记' }),
                        read_note: t('tool_read_note', { defaultValue: '读取笔记内容' }),
                        create_note: t('tool_create_note', { defaultValue: '创建知识库笔记' }),
                        update_note: t('tool_update_note', { defaultValue: '更新知识库笔记' }),
                        append_note: t('tool_append_note', { defaultValue: '追加笔记内容' }),
                        lookup_style_guide: t('tool_lookup_style_guide', { defaultValue: '查询编辑规范与文风' }),
                        verify_fact: t('tool_verify_fact', { defaultValue: '核查事实来源' }),
                        check_citation: t('tool_check_citation', { defaultValue: '检查引用规范' }),
                      };
                      return (
                        <div key={tcIdx} className="overflow-hidden rounded-xl border border-indigo-100 dark:border-indigo-900/30 bg-gradient-to-r from-indigo-50/50 to-white dark:from-indigo-950/20 dark:to-transparent shadow-sm">
                          <div className="flex items-center px-3 py-2 text-[12px] text-slate-700 dark:text-indigo-200 font-medium">
                            {tc.status === 'running' ? (
                                <Loader2 size={13} className="text-indigo-500 dark:text-indigo-400 animate-spin mr-2 shrink-0" />
                            ) : tc.status === 'success' ? (
                                <CheckCircle2 size={13} className="text-emerald-500 dark:text-emerald-400 mr-2 shrink-0" />
                            ) : (
                                <CircleAlert size={13} className="text-red-500 dark:text-red-400 mr-2 shrink-0" />
                            )}
                            <span className="truncate">{toolNameMap[tc.name] || tc.name}</span>
                          </div>
                          {tc.status !== 'running' && tc.result && (
                            <div className="px-3 pb-2 pt-0.5">
                              <div className="text-[11px] text-slate-500 dark:text-indigo-300/70 border-l-[1.5px] border-indigo-200 dark:border-indigo-800 pl-2 py-0.5 whitespace-pre-wrap font-sans">
                                  {tc.result}
                              </div>
                            </div>
                          )}
                        </div>
                      )
                    })}
                  </div>
                )}

                {msg.role === 'assistant' && msg.citations && msg.citations.length > 0 && (
                  <div className="w-full mt-2 rounded-xl border border-zinc-200/80 dark:border-[var(--color-kb-panel-border)]/55 bg-white/70 dark:bg-[var(--color-kb-panel-hover)]/60 px-3 py-2">
                    <div className="flex items-center gap-1.5 text-[11px] font-semibold text-zinc-500 dark:text-[var(--color-kb-text-muted)]">
                      <BookOpen size={12} className="opacity-70" />
                      <span>{t('aiSources', { defaultValue: '参考来源' })}</span>
                    </div>
                    <ul className="mt-1 space-y-1">
                      {msg.citations.map((citation, citationIdx) => (
                        <li
                          key={`${citation.documentId ?? citation.conceptId ?? 'citation'}-${citationIdx}`}
                          className="text-[11px] leading-snug text-zinc-600 dark:text-[var(--color-kb-text-muted)]"
                        >
                          <span className="font-medium text-zinc-700 dark:text-[var(--color-kb-text)]">
                            {citation.title}
                          </span>
                          {citation.snippet && (
                            <div className="truncate opacity-80">{citation.snippet}</div>
                          )}
                        </li>
                      ))}
                    </ul>
                  </div>
                )}
                {onApplyAssistantText && msg.role === 'assistant' && !msg.isError && !isTyping && !isBlank(msg.content) && (
                  <div className="mt-1.5 flex flex-wrap items-center gap-1.5">
                    <button
                      type="button"
                      onClick={() => onApplyAssistantText(msg.content, 'insert')}
                      data-testid="knowledgebase-pc-ai-apply-insert"
                      className="rounded-md border border-[var(--color-kb-panel-border)] bg-[var(--color-kb-editor)] px-2 py-1 text-[11px] font-medium text-[var(--color-kb-text)] transition-colors hover:border-[var(--color-kb-accent)] hover:text-[var(--color-kb-accent)]"
                    >
                      {t('applyInsertToDocument', { defaultValue: '插入到文档' })}
                    </button>
                    <button
                      type="button"
                      onClick={() => onApplyAssistantText(msg.content, 'replace')}
                      data-testid="knowledgebase-pc-ai-apply-replace"
                      className="rounded-md border border-[var(--color-kb-panel-border)] bg-[var(--color-kb-editor)] px-2 py-1 text-[11px] font-medium text-[var(--color-kb-text)] transition-colors hover:border-[var(--color-kb-accent)] hover:text-[var(--color-kb-accent)]"
                    >
                      {t('applyReplaceSelection', { defaultValue: '替换选中' })}
                    </button>
                  </div>
                )}
             </div>
          </div>
        ))}

        {isTyping && (
           <div className="flex items-center space-x-2 text-zinc-400 dark:text-[var(--color-kb-text-muted)] mt-2 font-medium">
              <Loader2 size={14} className="animate-spin text-indigo-500" />
              <span className="text-xs">{selectedAgent
                ? t('writingAgentProcessing', { defaultValue: '智能体正在写作...' })
                : t('aiProcessing')}</span>
           </div>
        )}
      </div>
      
      {/* Selected References Display */}
      {selectedReferences.length > 0 && (
        <div className="px-4 py-2.5 border-t border-zinc-200 dark:border-[var(--color-kb-editor-border)] bg-[#fafafa] dark:bg-[var(--color-kb-panel)] flex flex-wrap gap-2 overflow-x-auto no-scrollbar shrink-0 shadow-[0_-4px_10px_-4px_rgba(0,0,0,0.02)] z-10">
          {selectedReferences.map(ref => (
            <div key={ref.id} className="flex items-center text-xs bg-indigo-50 dark:bg-[var(--color-kb-editor)] border border-indigo-200/50 dark:border-[var(--color-kb-accent)]/30 text-indigo-600 dark:text-[var(--color-kb-accent)] px-2 py-1 rounded-md shadow-sm">
              <File size={12} className="mr-1.5 opacity-80" />
              <span className="truncate max-w-[100px] font-bold">{ref.title}</span>
              <button
                onClick={() => toggleReference(ref)}
                aria-label={t('delete', { ns: 'common' })}
                className="ml-1.5 p-0.5 hover:bg-indigo-200/50 dark:hover:bg-[var(--color-kb-accent)]/10 rounded-full transition-colors opacity-70 hover:opacity-100"
              >
                <X size={12} />
              </button>
            </div>
          ))}
        </div>
      )}

      {/* Document Selector Popover */}
      {isDocSelectorOpen && (
        <div className="absolute bottom-[75px] left-4 right-4 bg-white dark:bg-[var(--color-kb-editor)] border border-zinc-200/80 dark:border-[var(--color-kb-panel-border)] shadow-2xl rounded-xl z-50 flex flex-col max-h-[240px] animate-in fade-in slide-in-from-bottom-2 overflow-hidden backdrop-blur-md">
          <div className="px-3.5 py-2.5 border-b border-zinc-100 dark:border-[var(--color-kb-panel-border)] text-xs font-bold text-zinc-500 dark:text-[var(--color-kb-text-muted)] flex justify-between items-center bg-[#fafafa]/50 dark:bg-transparent">
            <span>{t('referToFiles', { ns: 'mcp' }) || '引入文档上下文'}</span>
            <button onClick={() => setIsDocSelectorOpen(false)} aria-label={t('close', { ns: 'kb' })} className="hover:bg-black/5 dark:hover:bg-[var(--color-kb-panel-hover)] rounded p-1 transition-colors">
              <X size={14} />
            </button>
          </div>
          <div className="overflow-y-auto p-1.5 py-1.5 user-select-none">
            {flatDocs.length === 0 ? (
              <div className="text-center text-xs text-zinc-400 dark:text-[var(--color-kb-text-muted)] py-6">{t('noDocAvailable', { ns: 'mcp' }) || '无可用文档'}</div>
            ) : (
              flatDocs.map(doc => {
                const isSelected = !!selectedReferences.find(d => d.id === doc.id);
                return (
                  <button
                    key={doc.id}
                    onClick={() => toggleReference(doc)}
                    className="w-full flex items-center px-2.5 py-2 hover:bg-black/5 dark:hover:bg-[var(--color-kb-panel-hover)] rounded-lg text-sm text-zinc-700 dark:text-[var(--color-kb-text)] transition-colors text-left"
                  >
                    <div className={`mr-2.5 flex items-center justify-center w-4 h-4 rounded border transition-colors ${isSelected ? 'border-indigo-500 bg-indigo-500 dark:border-[var(--color-kb-accent)] dark:bg-[var(--color-kb-accent)] text-white shadow-sm' : 'border-zinc-300 dark:border-[var(--color-kb-text-muted)]'}`}>
                      {isSelected && <Check size={10} strokeWidth={3} />}
                    </div>
                    <File size={14} className="mr-2 text-zinc-400 dark:text-[var(--color-kb-text-muted)]" />
                    <span className="truncate flex-1 font-medium">{doc.title}</span>
                  </button>
                );
              })
            )}
          </div>
        </div>
      )}

      <AiAssistantInput
        inputValue={inputValue}
        setInputValue={setInputValue}
        isTyping={isTyping}
        selectedReferences={selectedReferences}
        isDocSelectorOpen={isDocSelectorOpen}
        setIsDocSelectorOpen={setIsDocSelectorOpen}
        handleSend={handleSend}
        handleAbort={handleAbort}
        handleKeyDown={handleKeyDown}
        t={t}
      />

      {isAgentPickerOpen && (
        <AgentSelectorModal
          onClose={() => setIsAgentPickerOpen(false)}
          onSelect={selectAgent}
        />
      )}

    </div>
  );
}
