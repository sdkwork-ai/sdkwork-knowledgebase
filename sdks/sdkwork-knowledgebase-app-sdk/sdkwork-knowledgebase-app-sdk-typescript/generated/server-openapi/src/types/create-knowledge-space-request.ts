import type { KnowledgeAgentKnowledgeMode } from './knowledge-agent-knowledge-mode';
import type { KnowledgeSpaceScope } from './knowledge-space-scope';

export interface CreateKnowledgeSpaceRequest {
  name: string;
  description?: string | null;
  /** When omitted, the tenant/organization default Provider selects the initial knowledge mode. Provide a value to override it explicitly. */
  knowledgeMode?: KnowledgeAgentKnowledgeMode;
  scope?: KnowledgeSpaceScope;
}
