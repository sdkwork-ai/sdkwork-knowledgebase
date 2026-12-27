import type { KnowledgeSpaceCategory } from './knowledge-space-category';
import type { KnowledgeSpaceScope } from './knowledge-space-scope';

export interface CreateKnowledgeSpaceRequest {
  name: string;
  description?: string | null;
  scope?: KnowledgeSpaceScope;
  /** Content category used by automation and skills to select the matching knowledge base. Defaults to general. */
  category?: KnowledgeSpaceCategory;
}
