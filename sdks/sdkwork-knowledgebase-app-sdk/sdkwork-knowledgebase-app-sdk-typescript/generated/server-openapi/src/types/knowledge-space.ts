import type { KnowledgeAgentKnowledgeMode } from './knowledge-agent-knowledge-mode';
import type { KnowledgeSpaceCategory } from './knowledge-space-category';
import type { KnowledgeSpaceScope } from './knowledge-space-scope';
import type { KnowledgeSpaceStatus } from './knowledge-space-status';

export interface KnowledgeSpace {
  id: string;
  uuid: string;
  /** Creating actor id as a decimal string; "0" marks a row created without a recorded authenticated actor. */
  createdBy?: string;
  name: string;
  description?: string | null;
  /** Short knowledge-base avatar/icon glyph chosen by the creator. Never a data URL or media path. */
  icon?: string | null;
  driveSpaceId?: string | null;
  status: KnowledgeSpaceStatus;
  okfBundleInitialized: boolean;
  knowledgeMode?: KnowledgeAgentKnowledgeMode;
  scope?: KnowledgeSpaceScope;
  /** Content category code maintained in kb_space_category. */
  category?: KnowledgeSpaceCategory;
}
