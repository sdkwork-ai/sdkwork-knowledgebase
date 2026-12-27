import type { KnowledgeAgentKnowledgeMode } from './knowledge-agent-knowledge-mode';
import type { KnowledgeSpaceCategory } from './knowledge-space-category';
import type { KnowledgeSpaceScope } from './knowledge-space-scope';
import type { KnowledgeSpaceStatus } from './knowledge-space-status';

export interface KnowledgeSpace {
  id: string;
  uuid: string;
  name: string;
  description?: string | null;
  driveSpaceId?: string | null;
  status: KnowledgeSpaceStatus;
  okfBundleInitialized: boolean;
  knowledgeMode?: KnowledgeAgentKnowledgeMode;
  scope?: KnowledgeSpaceScope;
  /** Content category code maintained in kb_space_category. */
  category?: KnowledgeSpaceCategory;
}
