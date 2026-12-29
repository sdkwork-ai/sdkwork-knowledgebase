import type { KnowledgeAgentKnowledgeMode } from './knowledge-agent-knowledge-mode';
import type { KnowledgeSpaceCategory } from './knowledge-space-category';
import type { KnowledgeSpaceScope } from './knowledge-space-scope';

export interface CreateKnowledgeSpaceRequest {
  name: string;
  description?: string | null;
  /** When omitted, the tenant/organization default Provider selects the initial knowledge mode. Provide a value to override it explicitly. */
  knowledgeMode?: KnowledgeAgentKnowledgeMode;
  scope?: KnowledgeSpaceScope;
  /** Content category code maintained in kb_space_category. Defaults to general when omitted and must exist in the caller's category catalog. */
  category?: KnowledgeSpaceCategory;
  /** Optional short knowledge-base avatar/icon glyph (emoji or icon token). */
  icon?: string | null;
}
