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
  scope?: KnowledgeSpaceScope;
  category?: KnowledgeSpaceCategory;
}
