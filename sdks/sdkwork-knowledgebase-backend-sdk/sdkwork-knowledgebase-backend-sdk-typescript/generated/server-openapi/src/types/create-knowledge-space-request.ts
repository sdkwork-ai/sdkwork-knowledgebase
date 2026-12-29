import type { KnowledgeSpaceCategory } from './knowledge-space-category';
import type { KnowledgeSpaceScope } from './knowledge-space-scope';

export interface CreateKnowledgeSpaceRequest {
  name: string;
  description?: string | null;
  scope?: KnowledgeSpaceScope;
  /** Content category code maintained in kb_space_category. Defaults to general when omitted and must exist in the caller's category catalog. */
  category?: KnowledgeSpaceCategory;
  /** Optional short knowledge-base avatar/icon glyph (emoji or icon token). */
  icon?: string | null;
}
