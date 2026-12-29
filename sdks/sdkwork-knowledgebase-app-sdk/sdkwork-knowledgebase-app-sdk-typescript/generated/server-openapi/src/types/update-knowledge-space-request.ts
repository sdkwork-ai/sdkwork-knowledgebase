import type { KnowledgeSpaceCategory } from './knowledge-space-category';
import type { KnowledgeSpaceScope } from './knowledge-space-scope';

export interface UpdateKnowledgeSpaceRequest {
  name?: string | null;
  description?: string | null;
  scope?: KnowledgeSpaceScope | null;
  /** Reclassifies the space to another category code that exists in kb_space_category. */
  category?: KnowledgeSpaceCategory | null;
  /** Replaces the short knowledge-base avatar/icon glyph; omitted keeps the stored value. */
  icon?: string | null;
}
