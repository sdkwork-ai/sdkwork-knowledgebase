import type { KnowledgeAgentKnowledgeMode } from './knowledge-agent-knowledge-mode';
import type { KnowledgeSpaceScope } from './knowledge-space-scope';

export interface CreateKnowledgeSpaceRequest {
  name: string;
  description?: string | null;
  knowledgeMode?: KnowledgeAgentKnowledgeMode;
  scope?: KnowledgeSpaceScope;
}
